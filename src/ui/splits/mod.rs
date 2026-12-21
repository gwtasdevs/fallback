use std::{
  collections::HashMap,
  sync::{Arc, Mutex},
};

use anyhow::Result;
use hudhook::imgui::{self, StyleColor, StyleVar, TextureId};

use crate::{
  fb::ApiMessage,
  gw::{Gw, models::map::InstanceType},
  ui::{FontType, Module, common::render, config::Config},
  utils::CONFIG_PATH,
};

pub mod config;
pub mod models;

pub struct Splits {
  gw: Arc<Gw>,
  current_attempt: Arc<Mutex<Option<models::attempt::Attempt>>>,
  _cleanup: Option<Box<dyn FnOnce() + Send + Sync>>,
}

impl Drop for Splits {
  fn drop(&mut self) {
    if let Some(cleanup) = self._cleanup.take() {
      cleanup();
    }
  }
}

impl Module for Splits {
  fn render(&mut self, ui: &imgui::Ui, _textures: &HashMap<&str, TextureId>, config: &mut Config) -> bool {
    if !config.splits.enabled {
      return false;
    }

    let mut config_changed = false;

    let instance_time = self.gw.map.get_instance_time();

    if config.splits.instance_timer.enabled
      && (self.gw.map.get_instance_type() == InstanceType::Explorable || !config.lock_windows)
    {
      let border_size = 10.;

      let _color_tokens = ui.push_style_color(StyleColor::WindowBg, config.splits.instance_timer.fill_color);
      let _style_tokens = [
        ui.push_style_var(StyleVar::WindowBorderSize(0.)),
        ui.push_style_var(StyleVar::WindowPadding([border_size, border_size])),
      ];

      ui.window("##splits_instance_timer")
        .collapsible(false)
        .movable(!config.lock_windows)
        .position(config.splits.instance_timer.position, imgui::Condition::FirstUseEver)
        .resizable(!config.lock_windows)
        .scroll_bar(false)
        .size(config.splits.instance_timer.size, imgui::Condition::FirstUseEver)
        .title_bar(false)
        .build(|| {
          let current_position = ui.window_pos();
          if current_position != config.splits.instance_timer.position {
            config.splits.instance_timer.position = current_position;
            config_changed = true;
          }

          let current_size = ui.window_size();
          if current_size != config.splits.instance_timer.size {
            config.splits.instance_timer.size = current_size;
            config_changed = true;
          }

          let font_id = ui.fonts().fonts()[FontType::SixtyFourPx as usize];
          let _font_token = ui.push_font(font_id);
          let [_, height] = config.splits.instance_timer.size;
          let scale = (height - border_size * 2.) / 64.;
          ui.set_window_font_scale(scale);
          ui.text_colored(
            config.splits.instance_timer.text_color,
            format_time(instance_time, false),
          );
        });
    }

    ui.window("Splits")
      .collapsed(config.splits.collapsed, imgui::Condition::FirstUseEver)
      .position(config.splits.position, imgui::Condition::FirstUseEver)
      .size(config.splits.size, imgui::Condition::FirstUseEver)
      .movable(!config.lock_windows)
      .resizable(!config.lock_windows)
      .scroll_bar(false)
      .build(|| {
        let collapsed = ui.is_window_collapsed();
        if collapsed != config.splits.collapsed {
          config.splits.collapsed = collapsed;
          config_changed = true;
        }

        let position = ui.window_pos();
        if position != config.splits.position {
          config.splits.position = position;

          if !ui.is_mouse_down(imgui::MouseButton::Left) {
            config_changed = true;
          }
        }

        let size = ui.window_size();
        if size != config.splits.size {
          config.splits.size = size;

          if !ui.is_mouse_down(imgui::MouseButton::Left) {
            config_changed = true;
          }
        }

        match self.gw.map.get_instance_type() {
          InstanceType::Explorable => {
            if let Ok(mut guard) = self.current_attempt.lock()
              && let Some(current_attempt) = guard.as_mut()
            {
              current_attempt.update_current_segment(instance_time);
              current_attempt.render(ui, &config.splits, instance_time, true);
            }
          }
          InstanceType::Outpost => {
            if let Ok(mut guard) = self.current_attempt.lock()
              && let Some(current_attempt) = guard.as_mut()
            {
              current_attempt.mark_complete();
              current_attempt.render(ui, &config.splits, instance_time, false);
            }
          }
          _ => {}
        }
      });

    config_changed
  }

  fn render_settings(&mut self, ui: &imgui::Ui, _textures: &HashMap<&str, TextureId>, config: &mut Config) -> bool {
    let mut config_changed = false;

    config_changed |= render::settings(ui, "Splits", &mut config.splits.enabled, || {
      ui.text("No settings available.");
    });

    config_changed
  }

  fn process_api_messages(&mut self, _config: &mut Config, _messages: &[ApiMessage]) -> bool {
    false
  }
}

pub fn init(gw: Arc<Gw>, lua: mlua::Lua) -> Result<Splits> {
  let splits_path = CONFIG_PATH.join("splits");
  std::fs::create_dir_all(&splits_path)?;

  let current_attempt = Arc::new(Mutex::new(None));
  let runs = Arc::new(models::SplitGroup::new(lua.clone(), splits_path, true));

  let gw_ref = gw.clone();
  let current_attempt_ref = current_attempt.clone();
  let hook_id = gw.map.register_map_loaded_hook(move |_| {
    if gw_ref.map.get_instance_type() == InstanceType::Explorable {
      if let Some(run) = runs.find_active_run() {
        *current_attempt_ref.lock().unwrap() = Some(models::attempt::Attempt::new(
          run.clone(),
          gw_ref.map.get_instance_time(),
        ));
      } else {
        *current_attempt_ref.lock().unwrap() = None;
      }
    }
  });

  Ok(Splits {
    gw: gw.clone(),
    current_attempt,
    _cleanup: Some(Box::new(move || {
      gw.ui.deregister_send_ui_message_hook(&hook_id);
    })),
  })
}

pub fn format_time(time_ms: u32, show_tenths: bool) -> String {
  let hours = time_ms / (1000 * 60 * 60);
  let time_ms = time_ms - hours * 1000 * 60 * 60;
  let minutes = time_ms / (1000 * 60);
  let time_ms = time_ms - minutes * 1000 * 60;
  let seconds = time_ms / 1000;
  let time_ms = time_ms - seconds * 1000;
  let tenths = time_ms / 100;

  if hours > 0 {
    if show_tenths {
      format!("{hours}:{minutes:02}:{seconds:02}.{tenths}")
    } else {
      format!("{hours}:{minutes:02}:{seconds:02}")
    }
  } else {
    if show_tenths {
      format!("{minutes:02}:{seconds:02}.{tenths}")
    } else {
      format!("{minutes:02}:{seconds:02}")
    }
  }
}
