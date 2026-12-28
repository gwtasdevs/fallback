use serde::{Deserialize, Serialize};

pub(super) fn serialize_as_flow<S: serde::Serializer>(value: &[f32; 2], serializer: S) -> Result<S::Ok, S::Error> {
  serde_saphyr::FlowSeq(*value).serialize(serializer)
}

use crate::{
  ui::{
    compass::config::CompassConfig, consumables::config::ConsumablesConfig, info::config::InfoConfig,
    overlays::config::OverlaysConfig, splits::config::SplitsConfig,
  },
  utils::{CONFIG_PATH, write_file},
};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
  pub compass: CompassConfig,
  pub consumables: ConsumablesConfig,
  pub info: InfoConfig,
  pub overlays: OverlaysConfig,
  pub splits: SplitsConfig,
  pub window: WindowConfig,

  /** If true then windows cannot be moved or resized. */
  pub lock_windows: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub position: [f32; 2],
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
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
        if let Ok(config) = serde_saphyr::from_str(&s) {
          Some(config)
        } else {
          log::error!("Couldn't load '{:?}', invalid yaml.", path);
          let _ = std::fs::rename(&path, path.with_added_extension("backup"));
          None
        }
      })
      .unwrap_or_default()
  }

  pub fn save(&self) {
    if let Ok(s) = serde_saphyr::to_string(self)
      && std::fs::create_dir_all(&*CONFIG_PATH).is_ok()
    {
      let _ = write_file(CONFIG_PATH.join("main.yaml"), s);
    }
  }
}
