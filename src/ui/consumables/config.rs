use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::fb;

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct ConsumablesConfig {
  pub enabled: bool,
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub position: [f32; 2],
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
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
