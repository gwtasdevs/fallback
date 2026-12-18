use serde::{Deserialize, Serialize};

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
