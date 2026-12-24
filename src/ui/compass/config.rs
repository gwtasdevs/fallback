use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct CompassConfig {
  pub enabled: bool,
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub position: [f32; 2],
  pub size: f32,
  #[serde(with = "crate::ui::common::color")]
  pub background_color: [f32; 4],
}

impl Default for CompassConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      position: [0., 0.],
      size: 200.,
      background_color: [0.6, 0.6, 0.6, 1.],
    }
  }
}
