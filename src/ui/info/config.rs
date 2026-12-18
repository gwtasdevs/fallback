use serde::{Deserialize, Serialize};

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
