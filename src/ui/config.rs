use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
  fb,
  utils::{CONFIG_PATH, write_file},
};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
  pub compass: CompassConfig,
  pub consumables: ConsumablesConfig,
  pub info: InfoConfig,
  pub overlays: OverlaysConfig,
  pub window: WindowConfig,

  /** If true then windows cannot be moved or resized. */
  pub lock_windows: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct CompassConfig {
  pub enabled: bool,
  pub position: [f32; 2],
  pub size: f32,
}

impl Default for CompassConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      position: [0., 0.],
      size: 200.,
    }
  }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct ConsumablesConfig {
  pub enabled: bool,
  pub position: [f32; 2],
  pub size: [f32; 2],
  pub collapsed: bool,
  pub icon_size: f32,
  pub selected: HashSet<fb::models::ConsumableId>,
  pub armed: bool,
}

impl Default for ConsumablesConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      position: [0., 0.],
      size: [100., 100.],
      collapsed: false,
      icon_size: 32.,
      selected: HashSet::new(),
      armed: false,
    }
  }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct InfoConfig {
  pub enabled: bool,
  pub position: [f32; 2],
  pub size: [f32; 2],
  pub collapsed: bool,
}

impl Default for InfoConfig {
  fn default() -> Self {
    Self {
      enabled: false,
      position: [0., 0.],
      size: [100., 100.],
      collapsed: false,
    }
  }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct OverlaysConfig {
  pub enabled: bool,
  pub skill_cooldown: bool,
  pub skill_effects_enabled: bool,
  pub skill_effects_flipped: bool,
  pub background_color: [f32; 3],
  pub fill_color: [f32; 3],
  pub text_color: [f32; 3],
}

impl Default for OverlaysConfig {
  fn default() -> Self {
    Self {
      enabled: false,
      skill_cooldown: true,
      skill_effects_enabled: true,
      skill_effects_flipped: false,
      background_color: [1., 1., 1.],
      fill_color: [0.5, 0.5, 0.75],
      text_color: [0., 0., 0.],
    }
  }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
  pub position: [f32; 2],
  pub size: [f32; 2],
  pub collapsed: bool,
}

impl Default for WindowConfig {
  fn default() -> Self {
    Self {
      position: [0., 0.],
      size: [300., 200.],
      collapsed: false,
    }
  }
}

impl Config {
  pub fn load() -> Self {
    let path = CONFIG_PATH.join("main.yaml");
    std::fs::read_to_string(&path)
      .ok()
      .and_then(|s| {
        if let Ok(config) = serde_yaml::from_str(&s) {
          Some(config)
        } else {
          log::error!("Couldn't load '{:?}', invalid yaml.", path);
          None
        }
      })
      .unwrap_or_default()
  }

  pub fn save(&self) {
    if let Ok(s) = serde_yaml::to_string(self)
      && std::fs::create_dir_all(&*CONFIG_PATH).is_ok()
    {
      let _ = write_file(CONFIG_PATH.join("main.yaml"), s);
    }
  }
}
