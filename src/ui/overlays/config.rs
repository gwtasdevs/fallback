use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct OverlaysConfig {
  pub enabled: bool,
  pub skill_cooldown: bool,
  pub skill_effects_enabled: bool,
  pub skill_effects_flipped: bool,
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
      fill_color: [0.5, 0.5, 0.75],
      text_color: [1., 1., 1.],
    }
  }
}
