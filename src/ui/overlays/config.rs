use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct OverlaysConfig {
  pub enabled: bool,
  pub effects: EffectsConfig,
  pub skillbar: SkillbarConfig,
}

impl Default for OverlaysConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      effects: EffectsConfig::default(),
      skillbar: SkillbarConfig::default(),
    }
  }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct EffectsConfig {
  pub enabled: bool,
  #[serde(with = "crate::ui::common::color")]
  pub fill_color: [f32; 4],
  #[serde(with = "crate::ui::common::color")]
  pub text_color: [f32; 4],
}

impl Default for EffectsConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      fill_color: [0., 0., 0., 0.5],
      text_color: [1., 1., 1., 1.],
    }
  }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillbarConfig {
  pub cooldown: SkillbarCooldownConfig,
  pub effects: SkillbarEffectsConfig,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct SkillbarCooldownConfig {
  pub enabled: bool,
  #[serde(with = "crate::ui::common::color")]
  pub fill_color: [f32; 4],
  #[serde(with = "crate::ui::common::color")]
  pub text_color: [f32; 4],
  pub text_size_multiplier: u32,
}

impl Default for SkillbarCooldownConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      fill_color: [0., 0., 0., 0.5],
      text_color: [1., 1., 1., 1.],
      text_size_multiplier: 2,
    }
  }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct SkillbarEffectsConfig {
  pub enabled: bool,
  pub flipped: bool,
  pub gap: f32,
  pub offset: f32,
  pub size: f32,
  #[serde(with = "crate::ui::common::color")]
  pub fill_color: [f32; 4],
  #[serde(with = "crate::ui::common::color")]
  pub text_color: [f32; 4],
}

impl Default for SkillbarEffectsConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      flipped: false,
      gap: 2.,
      offset: 10.,
      size: 18.,
      fill_color: [0.5, 0.5, 0.75, 1.],
      text_color: [1., 1., 1., 1.],
    }
  }
}
