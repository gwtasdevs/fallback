use std::{
  collections::HashMap,
  ffi::CString,
  sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
  },
  time::{Duration, Instant},
};

use anyhow::Result;
use hudhook::{
  ImguiRenderLoop, RenderContext,
  imgui::{self, FontConfig, FontGlyphRanges, FontSource, TextureId},
};
use mlua::state::{GcGenParams, GcMode};
use strum::IntoEnumIterator;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio_util::sync::CancellationToken;
use windows::Win32::{
  Foundation::{HWND, LPARAM, LRESULT, WPARAM},
  UI::{
    Input::KeyboardAndMouse::{GetActiveWindow, GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON},
    Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
    WindowsAndMessaging::{
      GetSystemMetrics, MB_ICONERROR, MB_OK, MessageBoxA, SM_SWAPBUTTON, WM_ACTIVATEAPP, WM_CAPTURECHANGED,
      WM_CONTEXTMENU, WM_KILLFOCUS, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_NCRBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
    },
  },
};
use windows_core::{PCSTR, s};

use crate::{
  fb,
  ui::common::{KeyState, lua::init_lua},
  utils::{self, CONFIG_PATH, IS_VSCODE_INSTALLED},
};

mod common;
mod compass;
pub mod config;
mod consumables;
mod info;
mod overlays;
mod scripts;
mod splits;

const CASCADIA_FONT: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/CascadiaCode.ttf"));
const FA_FONT: &[u8] = include_bytes!(concat!(
  env!("CARGO_MANIFEST_DIR"),
  "/assets/Font Awesome 7 Free-Solid-900.otf"
));
static DEFAULT_SCRIPTS: include_dir::Dir<'_> = include_dir::include_dir!("$CARGO_MANIFEST_DIR/default_scripts");

static IS_IMGUI_CAPTURING_MOUSE: AtomicBool = AtomicBool::new(false);
static IS_RIGHT_MOUSE_DOWN: AtomicBool = AtomicBool::new(false);

const WND_PROC_HOOK_SUBCLASS_ID: usize = 17563;

#[derive(Eq, Hash, PartialEq)]
pub enum FontType {
  Default,
  Default2X,
  Default3X,
  SixtyFourPx,
}

pub trait Module: Send + Sync {
  fn render(
    &mut self,
    ui: &imgui::Ui,
    textures: &HashMap<&'static str, TextureId>,
    config: &mut config::Config,
  ) -> bool;

  fn render_settings(
    &mut self,
    ui: &imgui::Ui,
    textures: &HashMap<&'static str, TextureId>,
    config: &mut config::Config,
  ) -> bool;

  fn process_api_messages(&mut self, config: &mut config::Config, messages: &[fb::ApiMessage]) -> bool;
}

type KeyStateSender = UnboundedSender<KeyState>;
type Modules = Vec<Box<dyn Module>>;

pub struct RenderLoop {
  cancel_token: CancellationToken,
  pub config: Option<config::Config>,
  config_unsaved_changes_since: Option<Instant>,
  pub api_message_receiver: Option<UnboundedReceiver<fb::ApiMessage>>,

  // The latest KeyState sender.
  pub key_state_sender: Option<KeyStateSender>,
  // Every time the modules are initiated, a new KeyState channel is created.
  // Keep a receiver so that we can always send key states into the latest channel.
  pub key_state_sender_receiver: Option<UnboundedReceiver<KeyStateSender>>,

  // The latest modules.
  pub modules: Option<Modules>,
  // The modules list changes, so use a receiver to keep up-to-date with the latest.
  pub modules_receiver: Option<UnboundedReceiver<Modules>>,

  pub textures: HashMap<&'static str, TextureId>,
}

impl Default for RenderLoop {
  fn default() -> Self {
    Self {
      cancel_token: CancellationToken::new(),
      config: None,
      config_unsaved_changes_since: None,
      api_message_receiver: None,
      key_state_sender: None,
      key_state_sender_receiver: None,
      modules: None,
      modules_receiver: None,
      textures: HashMap::new(),
    }
  }
}

impl ImguiRenderLoop for RenderLoop {
  fn initialize(&mut self, ctx: &mut imgui::Context, render_ctx: &mut dyn RenderContext) {
    log::debug!("RenderLoop initialize fn called");

    ctx.set_ini_filename(None);

    let size_pixels = 14.;
    let default_font_config = FontConfig {
      pixel_snap_h: true,
      size_pixels,
      ..FontConfig::default()
    };

    let fa_font_config = FontConfig {
      glyph_offset: [0.5, 1.],
      glyph_ranges: FontGlyphRanges::from_slice(&[0xe000, 0xf8ff, 0]), // Unicode Private Use Area
      pixel_snap_h: true,
      size_pixels,
      ..FontConfig::default()
    };

    // The order of .add_font calls must match the FontType enum declared above.
    let fonts = ctx.fonts();
    let data = CASCADIA_FONT;
    fonts.add_font(&[
      FontSource::TtfData {
        data,
        size_pixels,
        config: Some(FontConfig::default()),
      },
      FontSource::TtfData {
        data: FA_FONT,
        size_pixels,
        config: Some(fa_font_config.clone()),
      },
    ]);

    fonts.add_font(&[FontSource::TtfData {
      data,
      size_pixels: size_pixels * 2.,
      config: Some(FontConfig {
        size_pixels: size_pixels * 2.,
        ..default_font_config.clone()
      }),
    }]);

    fonts.add_font(&[FontSource::TtfData {
      data,
      size_pixels: size_pixels * 3.,
      config: Some(FontConfig {
        size_pixels: size_pixels * 3.,
        ..default_font_config.clone()
      }),
    }]);

    fonts.add_font(&[FontSource::TtfData {
      data,
      size_pixels: 64.,
      config: Some(FontConfig {
        size_pixels: 64.,
        ..default_font_config.clone()
      }),
    }]);

    for consumable_id in crate::fb::models::ConsumableId::iter() {
      let asset_id = consumables::textures::get_texture_asset_id(&consumable_id);
      if let Some(image_asset) = crate::assets::get_image(asset_id) {
        if let Ok(texture_id) = render_ctx.load_texture(image_asset.data, image_asset.width, image_asset.height) {
          log::debug!("Texture loaded for asset_id: {}", asset_id);
          self.textures.insert(asset_id, texture_id);
        }
      } else {
        log::warn!("No image found for asset_id: {}", asset_id);
      }
    }

    let style = ctx.style_mut();
    style.anti_aliased_fill = false;
    style.indent_spacing = 5.;

    if self.config.is_none() {
      init_panic_hook();
      if let Err(err) = init_logs() {
        log::error!("Failed to initialize logs: {}", err);
      }
      if let Err(err) = init_default_scripts() {
        log::error!("Failed to initialize default scripts: {}", err);
      }

      self.config = Some(config::Config::load());

      let cancel_token = self.cancel_token.clone();
      let (api_message_receiver, key_state_sender_receiver, modules_receiver) = init_modules(cancel_token).unwrap();
      self.api_message_receiver = Some(api_message_receiver);
      self.key_state_sender_receiver = Some(key_state_sender_receiver);
      self.modules_receiver = Some(modules_receiver);

      // set wnd_proc hook for custom processing of mouse events
      let _ = unsafe { SetWindowSubclass(GetActiveWindow(), Some(wnd_proc_hook), WND_PROC_HOOK_SUBCLASS_ID, 0) };
      log::debug!("wnd_proc hook initialized");
    }
  }

  fn before_wnd_proc(&self, _hwnd: HWND, _umsg: u32, _wparam: WPARAM, _lparam: LPARAM) -> hudhook::BeforeWndProc {
    if IS_RIGHT_MOUSE_DOWN.load(Ordering::Relaxed) {
      // If the right mouse button is down then the user is panning the camera,
      // so do not send any mouse or key events to imgui.

      // check the hardware state of the mouse button to make sure that the right mouse button really is down.
      let vk = unsafe {
        if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
          VK_LBUTTON
        } else {
          VK_RBUTTON
        }
      };
      let is_right_mouse_down = unsafe { GetAsyncKeyState(vk.0 as i32) < 0 };

      if is_right_mouse_down {
        return hudhook::BeforeWndProc::Break;
      }
    }

    hudhook::BeforeWndProc::Continue
  }

  fn before_render(&mut self, ctx: &mut imgui::Context, _render_context: &mut dyn RenderContext) {
    let io = ctx.io();

    if io.want_capture_mouse {
      IS_IMGUI_CAPTURING_MOUSE.store(true, Ordering::Relaxed);
      return;
    }

    if let Some(config) = self.config.as_ref()
      && config.compass.enabled
    {
      let [x, y] = io.mouse_pos;

      let [center_x, center_y] = config.compass.position;
      let radius = config.compass.size * 0.5;
      let min_bounds = [center_x - radius, center_y - radius];
      let max_bounds = [center_x + radius, center_y + radius];
      if x >= min_bounds[0] && x <= max_bounds[0] && y >= min_bounds[1] && y <= max_bounds[1] {
        IS_IMGUI_CAPTURING_MOUSE.store(true, Ordering::Relaxed);
        return;
      }
    }

    IS_IMGUI_CAPTURING_MOUSE.store(false, Ordering::Relaxed);
  }

  fn render(&mut self, ui: &mut imgui::Ui) {
    if let Some(config) = self.config.as_mut() {
      let mut config_changed = false;

      let mut api_messages = vec![];
      if let Some(receiver) = self.api_message_receiver.as_mut() {
        while let Ok(message) = receiver.try_recv() {
          api_messages.push(message);
        }
      }

      // update self.key_state_sender
      if let Some(receiver) = self.key_state_sender_receiver.as_mut() {
        let mut key_state_sender = None;
        while let Ok(k) = receiver.try_recv() {
          key_state_sender = Some(k);
        }

        if key_state_sender.is_some() {
          self.key_state_sender = key_state_sender;
        }
      }

      // update self.modules
      if let Some(receiver) = self.modules_receiver.as_mut() {
        let mut modules = None;

        while let Ok(m) = receiver.try_recv() {
          modules = Some(m);
        }

        if modules.is_some() {
          self.modules = modules;
        }
      }

      if let Some(key_state_sender) = self.key_state_sender.as_ref()
        && let Err(err) = key_state_sender.send(KeyState::new(ui))
      {
        log::error!("Failed to send keystroke: {}", err);
      }

      if self.modules.as_ref().is_some_and(|modules| modules.is_empty()) {
        // do not even render the main window if we have loaded but there are no modules (happens if in PvP map).
        return;
      }

      ui.window("Fallback!")
        .collapsed(config.window.collapsed, imgui::Condition::FirstUseEver)
        .position(config.window.position, imgui::Condition::FirstUseEver)
        .size(config.window.size, imgui::Condition::FirstUseEver)
        .movable(!config.lock_windows)
        .resizable(!config.lock_windows)
        .build(|| {
          let collapsed = ui.is_window_collapsed();
          if collapsed != config.window.collapsed {
            config.window.collapsed = collapsed;
            config_changed = true;
          }

          let position = ui.window_pos();
          if position != config.window.position {
            config.window.position = position;
            config_changed = true;
          }

          let size = ui.window_size();
          if size != config.window.size {
            config.window.size = size;
            config_changed = true;
          }

          if let Some(modules) = self.modules.as_mut() {
            let _render_settings_token = ui.push_id("render_settings");
            for (i, module) in modules.iter_mut().enumerate() {
              let _token = ui.push_id_usize(i);
              if module.render_settings(ui, &self.textures, config) {
                config_changed = true;
              }
            }

            if ui.checkbox("Lock windows", &mut config.lock_windows) {
              config_changed = true;
            }
          } else {
            ui.text("Loading...");
          }

          if ui.button("Exit Fallback!") {
            exit(self.cancel_token.clone());
          }
        });

      if let Some(modules) = self.modules.as_mut() {
        let _render_token = ui.push_id("render");

        for (i, module) in modules.iter_mut().enumerate() {
          let _token = ui.push_id_usize(i);

          if module.process_api_messages(config, &api_messages) {
            config_changed = true;
          }

          if module.render(ui, &self.textures, config) {
            config_changed = true;
          }
        }
      }

      if config_changed {
        self.config_unsaved_changes_since = Some(Instant::now());
      } else if self
        .config_unsaved_changes_since
        .is_some_and(|since| since.elapsed() > Duration::from_secs(3))
      {
        config.save();
        self.config_unsaved_changes_since = None;
      }
    }
  }
}

fn init_panic_hook() {
  let old_panic_hook = std::panic::take_hook();
  std::panic::set_hook(Box::new(move |panic_info| {
    let msg = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
      *s
    } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
      s.as_str()
    } else {
      "An unexpected panic occurred."
    };

    let location = panic_info
      .location()
      .map(|l| format!(" at {}:{}", l.file(), l.line()))
      .unwrap_or_default();

    let backtrace = std::backtrace::Backtrace::force_capture();

    let msg = format!("Panic: {msg}\n{location}\n");
    log::error!("{msg}{backtrace}");
    let msg = CString::new(msg).unwrap_or_default();

    unsafe {
      MessageBoxA(
        None,
        PCSTR::from_raw(msg.as_ptr() as *const u8),
        s!("Fallback panicked!"),
        MB_OK | MB_ICONERROR,
      );
    };
    old_panic_hook(panic_info);
  }));
}

fn init_default_scripts() -> Result<()> {
  for dir in DEFAULT_SCRIPTS.dirs() {
    if CONFIG_PATH.join(dir.path()).exists() {
      return Ok(());
    }
  }

  log::info!("No scripts found, initializing with the defaults.");
  DEFAULT_SCRIPTS.extract(&*CONFIG_PATH)?;
  Ok(())
}

fn init_logs() -> Result<()> {
  #[cfg(debug_assertions)]
  {
    unsafe { std::env::set_var("RUST_LIB_BACKTRACE", "1") };
  }

  // TODO: label log files by date, erase old ones
  let log_path = utils::CONFIG_PATH.join("logs");
  std::fs::create_dir_all(&log_path)?;
  let log_file = std::fs::OpenOptions::new()
    .create(true)
    .append(true)
    .open(log_path.join("log.txt"))?;

  let log_level = if cfg!(debug_assertions) {
    log::LevelFilter::Debug
  } else {
    log::LevelFilter::Info
  };
  simplelog::WriteLogger::init(log_level, simplelog::Config::default(), log_file)?;
  log::debug!("Logging initialized.");

  let _ = *IS_VSCODE_INSTALLED;

  Ok(())
}

fn init_modules(
  cancel_token: CancellationToken,
) -> Result<(
  UnboundedReceiver<fb::ApiMessage>,
  UnboundedReceiver<KeyStateSender>,
  UnboundedReceiver<Modules>,
)> {
  let (api_message_sender, api_message_receiver) = tokio::sync::mpsc::unbounded_channel();
  let (key_state_sender_sender, key_state_sender_receiver) = tokio::sync::mpsc::unbounded_channel();
  let (modules_sender, modules_receiver) = tokio::sync::mpsc::unbounded_channel();

  std::thread::spawn(move || -> Result<()> {
    let tokio_runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
    let handle = tokio_runtime.handle().clone();
    tokio_runtime.block_on(async move {
      if let Err(err) = sync_modules(
        api_message_sender,
        key_state_sender_sender,
        modules_sender,
        handle,
        cancel_token,
      )
      .await
      {
        log::error!("Failed creating modules: {}.", err);
      }
    });

    Ok(())
  });

  Ok((api_message_receiver, key_state_sender_receiver, modules_receiver))
}

async fn sync_modules(
  api_message_sender: UnboundedSender<fb::ApiMessage>,
  key_state_sender_sender: UnboundedSender<KeyStateSender>,
  modules_sender: UnboundedSender<Modules>,
  handle: tokio::runtime::Handle,
  cancel_token: CancellationToken,
) -> Result<()> {
  let fb = Arc::new(fb::Fb::new(api_message_sender));
  log::debug!("FB API initialized.");

  let gw = Arc::new(crate::gw::init()?);
  let gw_ref = gw.clone();
  log::debug!("GW API initialized.");

  let lua = init_lua(fb.clone(), gw.clone());
  lua.gc_set_mode(GcMode::Generational(GcGenParams::default()));
  log::debug!("Lua initialized.");

  let cancel_token_ref = cancel_token.clone();

  let create_modules = move || -> Result<Modules> {
    let (key_state_sender, key_state_receiver) = tokio::sync::mpsc::unbounded_channel();
    key_state_sender_sender.send(key_state_sender)?;

    Ok(vec![
      Box::new(compass::init(gw.clone(), lua.clone(), cancel_token.child_token())?),
      Box::new(consumables::init(gw.clone())?),
      Box::new(info::init(gw.clone(), cancel_token.child_token())?),
      Box::new(overlays::init(gw.clone())?),
      Box::new(splits::init(gw.clone(), lua.clone(), cancel_token.child_token())?),
      Box::new(scripts::init(
        gw.clone(),
        lua.clone(),
        key_state_receiver,
        handle.clone(),
        cancel_token.child_token(),
      )?),
    ])
  };

  modules_sender.send(create_modules()?)?;
  log::debug!("UI Modules sync initialized");

  // disable all modules when in a pvp map
  let is_last_map_pvp = AtomicBool::new(false);
  let gw = gw_ref.clone();
  let map_loaded_hook_id = gw_ref.map.register_map_loaded_hook(move |_| {
    if let Some(map_id) = gw.map.get_map_id() {
      let is_pvp_map = gw.map.get_is_pvp_map(map_id);
      let was_pvp_map = is_last_map_pvp.swap(is_pvp_map, Ordering::Relaxed);

      if was_pvp_map && !is_pvp_map {
        log::debug!("In a non-PvP map, re-initializing all modules.");
        let _ = modules_sender.send(create_modules().unwrap());
      } else if !was_pvp_map && is_pvp_map {
        log::debug!("In a PvP map, all dropping modules.");
        let _ = modules_sender.send(vec![]);
      }
    }
  });

  scopeguard::defer! {
    gw_ref.ui.deregister_send_ui_message_hook(&map_loaded_hook_id);
    log::debug!("UI modules have stopped syncing.");
  }

  cancel_token_ref.cancelled().await;

  Ok(())
}

fn exit(cancel_token: CancellationToken) {
  log::debug!("Exiting fallback");

  let _ = unsafe { RemoveWindowSubclass(GetActiveWindow(), Some(wnd_proc_hook), WND_PROC_HOOK_SUBCLASS_ID) };
  cancel_token.cancel();
  hudhook::eject();
}

unsafe extern "system" fn wnd_proc_hook(
  hwnd: HWND,
  msg: u32,
  wparam: WPARAM,
  lparam: LPARAM,
  _id_subclass: usize,
  _ref_data: usize,
) -> LRESULT {
  match msg {
    WM_LBUTTONDBLCLK | WM_LBUTTONDOWN => {
      // Block a left mouse click message from reaching Guild Wars if:
      // 1. the mouse is hovering over an imgui window, and
      // 2. the right mouse button is not held down.
      // This is to prevent clicks intended for imgui from affecting the game, but still allows the user
      // to walk by holding right+left mouse buttons, even whilst hovered over the imgui window.
      if IS_IMGUI_CAPTURING_MOUSE.load(Ordering::Relaxed) && !IS_RIGHT_MOUSE_DOWN.load(Ordering::Relaxed) {
        return LRESULT(1);
      }
    }
    WM_RBUTTONDOWN => {
      IS_RIGHT_MOUSE_DOWN.store(true, Ordering::Relaxed);
    }
    WM_ACTIVATEAPP if wparam.0 == 0 => {
      IS_RIGHT_MOUSE_DOWN.store(false, Ordering::Relaxed);
    }
    WM_CAPTURECHANGED | WM_CONTEXTMENU | WM_KILLFOCUS | WM_NCRBUTTONUP | WM_RBUTTONUP => {
      IS_RIGHT_MOUSE_DOWN.store(false, Ordering::Relaxed);
    }
    _ => {}
  }

  // pass the message through to Guild Wars
  unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
