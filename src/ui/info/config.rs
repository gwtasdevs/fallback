use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct InfoConfig {
  pub enabled: bool,
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub position: [f32; 2],
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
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
