use std::{collections::HashMap, sync::Arc};

use anyhow::Result;
use hudhook::imgui::{self, TextureId};

use crate::{
  fb::ApiMessage,
  gw::Gw,
  ui::{Module, common::render, config::Config},
  utils::CONFIG_PATH,
};

pub mod config;
pub mod models;

pub struct Splits {
  gw: Arc<Gw>,
  splits_root: models::SplitGroup,
}

impl Module for Splits {
  fn render(&mut self, ui: &imgui::Ui, _textures: &HashMap<&str, TextureId>, config: &mut Config) -> bool {
    if !config.splits.enabled {
      return false;
    }

    let mut config_changed = false;

    let instance_time = self.gw.map.get_instance_time();

    ui.window("Splits")
      .collapsed(config.splits.collapsed, imgui::Condition::FirstUseEver)
      .position(config.splits.position, imgui::Condition::FirstUseEver)
      .size(config.splits.size, imgui::Condition::FirstUseEver)
      .movable(!config.lock_windows)
      .resizable(!config.lock_windows)
      .build(|| {
        let position = ui.window_pos();
        if position != config.splits.position && !ui.is_mouse_down(imgui::MouseButton::Left) {
          config.splits.position = position;
          config_changed = true;
        }

        let size = ui.window_size();
        if size != config.splits.size && !ui.is_mouse_down(imgui::MouseButton::Left) {
          config.splits.size = size;
          config_changed = true;
        }
      });

    config_changed
  }

  fn render_settings(&mut self, ui: &imgui::Ui, _textures: &HashMap<&str, TextureId>, config: &mut Config) -> bool {
    render::settings(ui, "Splits", &mut config.splits.enabled, || {
      ui.text("No settings available.");
    })
  }

  fn process_api_messages(&mut self, _config: &mut Config, _messages: &[ApiMessage]) -> bool {
    false
  }
}

pub fn init(gw: Arc<Gw>, lua: Arc<mlua::Lua>) -> Result<Splits> {
  let splits_path = CONFIG_PATH.join("splits");
  std::fs::create_dir_all(&splits_path)?;

  let splits_root = models::SplitGroup::new(lua.clone(), splits_path, true);

  Ok(Splits { gw, splits_root })
}
