use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct InstanceTimerConfig {
  pub enabled: bool,
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub position: [f32; 2],
  pub size: f32,
  #[serde(with = "crate::ui::common::color")]
  pub fill_color: [f32; 4],
  #[serde(with = "crate::ui::common::color")]
  pub text_color: [f32; 4],
}

impl Default for InstanceTimerConfig {
  fn default() -> Self {
    Self {
      enabled: false,
      position: [0., 0.],
      size: 100.,
      fill_color: [0., 0., 0., 0.5],
      text_color: [1., 1., 1., 1.],
    }
  }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, strum::AsRefStr, strum::VariantArray)]
pub enum ComparisonDisplay {
  /** Do not show this comparison. */
  Disabled,
  /** Compare with the best time ever seen, including failed attempts. */
  All,
  /**
   * Compare with the best time seen for a completed attempt.
   * If there are no completed attempts, use runs with the most completed segments.
   */
  OnlyCompleted,
  /**
   * Compare only with the attempt with the best overall completion time.
   * If there are no completed attempts, use the run with the best time out of runs with the most completed segments.
   */
  OnlyBestAttempt,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct SplitsConfig {
  pub enabled: bool,
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub position: [f32; 2],
  #[serde(serialize_with = "crate::ui::config::serialize_as_flow")]
  pub size: [f32; 2],
  pub collapsed: bool,
  pub instance_timer: InstanceTimerConfig,
  pub splits_enabled: bool,
  pub auto_scroll_after: Option<u32>,

  /** Compare the current with past attempts by the total run time when each segment completed. */
  pub run_time_comparison: ComparisonDisplay,

  /** Compare the current with past attempts by the time taken to complete each segment. */
  pub segment_comparison: ComparisonDisplay,
}

impl Default for SplitsConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      position: [0., 0.],
      size: [300., 400.],
      collapsed: false,
      instance_timer: InstanceTimerConfig::default(),
      splits_enabled: true,
      auto_scroll_after: Some(3000),
      run_time_comparison: ComparisonDisplay::OnlyBestAttempt,
      segment_comparison: ComparisonDisplay::All,
    }
  }
}
