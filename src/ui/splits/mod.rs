use std::{
  collections::HashMap,
  sync::{Arc, Mutex},
  time::Duration,
};

use anyhow::Result;
use arc_swap::ArcSwap;
use hudhook::imgui::{self, StyleColor, StyleVar, TextureId};
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebouncedEventBatch, Debouncer, new_debouncer};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio_util::sync::{CancellationToken, DropGuard};

use crate::{
  fb::ApiMessage,
  gw::{
    Gw,
    models::map::{InstanceType, MapId},
  },
  ui::{
    FontType, Module,
    common::render,
    config::Config,
    splits::{config::ComparisonDisplay, models::attempt::Attempt},
  },
  utils::CONFIG_PATH,
};

pub mod config;
pub mod models;

pub struct Splits {
  // drop order is important here
  _debouncer: Debouncer<RecommendedWatcher>,
  gw: Arc<Gw>,
  current_attempt: Arc<Mutex<Option<models::attempt::Attempt>>>,
  runs: Arc<ArcSwap<models::SplitGroup>>,
  _cleanup: Option<Box<dyn FnOnce() + Send + Sync>>,
  _cancel_guard: DropGuard,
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

    let instance_type = self.gw.map.get_instance_type();
    if instance_type == InstanceType::Loading {
      return false;
    }

    let mut config_changed = false;

    let instance_time = self.gw.map.get_instance_time();

    if config.splits.instance_timer.enabled {
      let border_size = 10.;

      let _color_tokens = ui.push_style_color(StyleColor::WindowBg, config.splits.instance_timer.fill_color);
      let _style_tokens = [
        ui.push_style_var(StyleVar::WindowBorderSize(0.)),
        ui.push_style_var(StyleVar::WindowPadding([border_size, border_size])),
      ];

      let height = config.splits.instance_timer.size;
      ui.window("##splits_instance_timer")
        .always_auto_resize(config.lock_windows)
        .collapsible(false)
        .movable(!config.lock_windows)
        .position(config.splits.instance_timer.position, imgui::Condition::FirstUseEver)
        .resizable(!config.lock_windows)
        .scroll_bar(false)
        .size([height * 2., height], imgui::Condition::FirstUseEver)
        .title_bar(false)
        .build(|| {
          let current_position = ui.window_pos();
          if current_position != config.splits.instance_timer.position {
            config.splits.instance_timer.position = current_position;
            config_changed = true;
          }

          let current_size = ui.window_size()[1];
          if current_size != config.splits.instance_timer.size {
            config.splits.instance_timer.size = current_size;
            config_changed = true;
          }

          let font_id = ui.fonts().fonts()[FontType::SixtyFourPx as usize];
          let _font_token = ui.push_font(font_id);
          let scale = (height - border_size * 2.) / 64.;
          let text = format_time(instance_time, false);
          ui.set_window_font_scale(scale);
          ui.text_colored(config.splits.instance_timer.text_color, text);
        });
    }

    if config.splits.splits_enabled {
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
            config_changed = true;
          }

          let size = ui.window_size();
          if size != config.splits.size {
            config.splits.size = size;
            config_changed = true;
          }

          if let Ok(mut guard) = self.current_attempt.lock()
            && let Some(current_attempt) = guard.as_mut()
          {
            current_attempt.render(
              ui,
              &config.splits,
              instance_time,
              instance_type == InstanceType::Explorable,
            );
          }
        });
    }

    if let Ok(mut guard) = self.current_attempt.lock()
      && let Some(current_attempt) = guard.as_mut()
    {
      if instance_type == InstanceType::Explorable {
        current_attempt.update_current_segment(instance_time);
      } else {
        current_attempt.mark_complete();
      }
    }

    config_changed
  }

  fn render_settings(&mut self, ui: &imgui::Ui, _textures: &HashMap<&str, TextureId>, config: &mut Config) -> bool {
    let mut config_changed = false;

    config_changed |= render::settings(ui, "Splits", &mut config.splits.enabled, || {
      if ui.checkbox("Enable instance timer", &mut config.splits.instance_timer.enabled) {
        config_changed = true;
      }

      if config.splits.instance_timer.enabled {
        if ui.color_edit4("Background color", &mut config.splits.instance_timer.fill_color) {
          config_changed = true;
        }
        if ui.color_edit4("Text color", &mut config.splits.instance_timer.text_color) {
          config_changed = true;
        }
      }

      ui.separator();

      if ui.checkbox("Enable splits window", &mut config.splits.splits_enabled) {
        config_changed = true;
      }

      let mut auto_scroll = config.splits.auto_scroll_after.unwrap_or(0);
      if ui.input_scalar("Auto scroll after", &mut auto_scroll).build() {
        config.splits.auto_scroll_after = if auto_scroll > 0 { Some(auto_scroll) } else { None };
        config_changed = true;
      }
      if ui.is_item_hovered() {
        ui.tooltip_text("Auto scroll to the current split after this many ms of inactivity. Set to 0 to disable.");
      }

      let text = match config.splits.run_time_comparison {
        ComparisonDisplay::Disabled => "Disabled",
        ComparisonDisplay::All => "All",
        ComparisonDisplay::OnlyBestAttempt => "Only Best Attempt",
        ComparisonDisplay::OnlyCompleted => "Only Completed",
      };
      if let Some(_token) = ui.begin_combo("Run time deltas", text) {
        if ui.selectable("Disabled") {
          config.splits.run_time_comparison = ComparisonDisplay::Disabled;
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text("Do not display the time delta between the current attempt and previous runs.");
        }

        if ui.selectable("All") {
          config.splits.run_time_comparison = ComparisonDisplay::All;
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text("Compare with the best time ever seen, including failed attempts.");
        }

        if ui.selectable("Only Completed") {
          config.splits.run_time_comparison = ComparisonDisplay::OnlyCompleted;
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text("Compare with the best time seen for a completed attempt. If there are no completed attempts, use runs with the most completed segments.");
        }

        if ui.selectable("Only Best Attempt") {
          config.splits.run_time_comparison = ComparisonDisplay::OnlyBestAttempt;
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text("Compare only with the attempt with the best overall completion time. If there are no completed attempts, use the run with the best time out of runs with the most completed segments.");
        }
      }
      if ui.is_item_hovered() {
        ui.tooltip_text("Compare the current with past attempts by the total run time when each segment completed.");
      }

      let text = match config.splits.segment_comparison {
        ComparisonDisplay::Disabled => "Disabled",
        ComparisonDisplay::All => "All",
        ComparisonDisplay::OnlyBestAttempt => "Only Best Attempt",
        ComparisonDisplay::OnlyCompleted => "Only Completed",
      };
      if let Some(_token) = ui.begin_combo("Segment times", text) {
        if ui.selectable("Disabled") {
          config.splits.run_time_comparison = ComparisonDisplay::Disabled;
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text(
            "Do not display the time for each split of the current attempt, or the delta with previous runs",
          );
        }

        if ui.selectable("All") {
          config.splits.run_time_comparison = ComparisonDisplay::All;
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text("Compare with the best time ever seen, including failed attempts.");
        }

        if ui.selectable("Only Completed") {
          config.splits.run_time_comparison = ComparisonDisplay::OnlyCompleted;
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text("Compare with the best time seen for a completed attempt. If there are no completed attempts, use runs with the most completed segments.");
        }

        if ui.selectable("Only Best Attempt") {
          config.splits.run_time_comparison = ComparisonDisplay::OnlyBestAttempt;
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text("Compare only with the attempt with the best overall completion time. If there are no completed attempts, use the run with the best time out of runs with the most completed segments.");
        }
      }
      if ui.is_item_hovered() {
        ui.tooltip_text("Compare the current with past attempts by the time taken to complete each segment.");
      }

      ui.text("Splits:");

      self.runs.load().render(ui, true);
    });

    config_changed
  }

  fn process_api_messages(&mut self, _config: &mut Config, _messages: &[ApiMessage]) -> bool {
    false
  }
}

pub fn init(gw: Arc<Gw>, lua: mlua::Lua, cancel_token: CancellationToken) -> Result<Splits> {
  let splits_path = CONFIG_PATH.join("splits");
  std::fs::create_dir_all(&splits_path)?;

  let (tx, on_file_event) = tokio::sync::mpsc::unbounded_channel();
  let mut debouncer = new_debouncer(Duration::from_millis(500), move |result| match result {
    Ok(events) => {
      let _ = tx.send(events);
    }
    Err(err) => {
      log::warn!("File watcher sent an error: {:?}", err);
    }
  })?;
  debouncer.watcher().watch(&splits_path, RecursiveMode::Recursive)?;
  log::debug!("File watcher initialized.");

  let current_attempt = Arc::new(Mutex::new(None));
  let runs = Arc::new(ArcSwap::from_pointee(models::SplitGroup::new(
    lua.clone(),
    splits_path,
    true,
  )));

  let (tx, on_map_changed) = tokio::sync::mpsc::unbounded_channel();
  let gw_ref = gw.clone();
  let on_map_changed_ui_hook_id = gw.map.register_map_loaded_hook(move |_| {
    let _ = tx.send(gw_ref.map.get_map_id());
  });

  let _cancel_guard = cancel_token.clone().drop_guard();
  let gw_ref = gw.clone();
  let runs_ref = runs.clone();
  let current_attempt_ref = current_attempt.clone();
  tokio::spawn(async move {
    let mut set = tokio::task::JoinSet::new();

    set.spawn(watch_map_loaded(
      gw_ref,
      runs_ref.clone(),
      current_attempt_ref,
      on_map_changed,
    ));

    set.spawn(watch_files(runs_ref.clone(), lua.clone(), on_file_event));

    cancel_token.cancelled().await;
    set.shutdown().await;
  });

  Ok(Splits {
    _debouncer: debouncer,
    gw: gw.clone(),
    current_attempt,
    runs,
    _cleanup: Some(Box::new(move || {
      gw.ui.deregister_send_ui_message_hook(&on_map_changed_ui_hook_id);
    })),
    _cancel_guard,
  })
}

pub async fn watch_map_loaded(
  gw: Arc<Gw>,
  runs: Arc<ArcSwap<models::SplitGroup>>,
  current_attempt: Arc<Mutex<Option<Attempt>>>,
  mut on_map_changed: UnboundedReceiver<Option<MapId>>,
) {
  log::debug!("watching for map changes");

  while on_map_changed.recv().await.is_some() {
    gw.map.wait_until_map_loaded().await;

    if gw.map.get_instance_type() == InstanceType::Explorable
      && let Some(run) = runs.load().find_active_run()
    {
      log::debug!("Starting split run: {}", run.name);
      *current_attempt.lock().unwrap() = Some(models::attempt::Attempt::new(run.clone(), 0));
    }
  }

  log::debug!("stopped watching for map changes");
}

pub async fn watch_files(
  runs: Arc<ArcSwap<models::SplitGroup>>,
  lua: mlua::Lua,
  mut on_file_events: UnboundedReceiver<DebouncedEventBatch>,
) {
  log::debug!("watching for file changes");

  let mut events = vec![];

  while on_file_events.recv_many(&mut events, 20).await > 0 {
    if !events.is_empty() {
      log::info!("Splits modified; reloading.");

      let updated_runs = models::SplitGroup::new(lua.clone(), runs.load().path.to_path_buf(), true);

      runs.store(Arc::new(updated_runs));
    }
  }

  log::debug!("stopped watching for file changes");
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
