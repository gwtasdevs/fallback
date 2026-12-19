use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct SplitsConfig {
  pub enabled: bool,
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub position: [f32; 2],
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub size: [f32; 2],
  pub collapsed: bool,
}

impl Default for SplitsConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      position: [0., 0.],
      size: [300., 200.],
      collapsed: false,
    }
  }
}
