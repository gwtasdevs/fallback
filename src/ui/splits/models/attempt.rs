use hudhook::imgui::{self, TableColumnFlags, TableColumnSetup, TableFlags};
use jiff::Timestamp;
use std::time::Instant;

use crate::ui::{
  common::render,
  splits::{
    config::{self, ComparisonDisplay},
    format_time,
    models::{SplitRun, history::History},
  },
};

pub struct Attempt {
  pub run: SplitRun,
  start_time: u32,
  finish_time: Option<Timestamp>,
  history: History,
  run_time_comparison_display: ComparisonDisplay,
  segment_comparison_display: ComparisonDisplay,
  run_time_comparisons: Vec<Option<u32>>,
  segment_comparisons: Vec<Option<u32>>,
  /**
   * Tuple.0: Instance time in ms when the segment was completed.
   * Tuple.1: Duration of the segment in ms.
   * Tuple.2: Duration of the run up to completion of this segment in ms.
   */
  pub segment_times: Vec<(u32, u32, u32)>,
  current_segment_index: usize,
  last_rendered_segment_index: usize,

  user_last_scroll_time: Option<Instant>,
  last_scroll_y: f32,
  scroll_animation: Option<render::Animation>,
}

impl Attempt {
  pub fn new(run: SplitRun, start_time: u32) -> Self {
    let run_path = run.path.clone();
    Self {
      run,
      start_time,
      finish_time: None,
      history: History::load(&run_path),
      run_time_comparison_display: ComparisonDisplay::Disabled,
      segment_comparison_display: ComparisonDisplay::Disabled,
      run_time_comparisons: vec![],
      segment_comparisons: vec![],
      segment_times: vec![],
      current_segment_index: 0,
      last_rendered_segment_index: 0,

      user_last_scroll_time: None,
      last_scroll_y: 0.,
      scroll_animation: None,
    }
  }

  pub fn update_current_segment(&mut self, now: u32) {
    if self.is_complete() {
      return;
    }

    for i in self.current_segment_index..self.run.segments.len() {
      match self.run.segments[i].done.call::<bool>(()) {
        Ok(true) => {
          self.current_segment_index = i + 1;

          if self.segment_times.len() <= i {
            let previous = self
              .segment_times
              .last()
              .map_or(self.start_time, |(timestamp, _, _)| *timestamp);

            self.segment_times.push((now, now - previous, now - self.start_time));

            if self.segment_times.len() == self.run.segments.len() {
              self.mark_complete();
              return;
            }
          }
        }
        Ok(false) => {
          return;
        }
        Err(err) => {
          log::error!(
            "Error evaluating 'complete' function for split segment '{}' in split run {:?}: {}",
            self.run.segments[i].name,
            self.run.path,
            err
          );
          return;
        }
      }
    }
  }

  pub fn is_complete(&self) -> bool {
    self.finish_time.is_some()
  }

  pub fn mark_complete(&mut self) {
    if self.finish_time.is_none() {
      self.finish_time = Some(Timestamp::now());
      let lua = self.run.format_lua_segments();
      let splits = self.segment_times.iter().map(|(_, time, _)| *time).collect();
      self.history.add(lua, splits);
      self.history.save_to_disk();
    }
  }

  pub fn render(&mut self, ui: &imgui::Ui, config: &config::SplitsConfig, instance_time: u32, is_active: bool) {
    ui.text(&self.run.name);
    ui.separator();

    if config.run_time_comparison != self.run_time_comparison_display
      || config.segment_comparison != self.segment_comparison_display
    {
      self.run_time_comparison_display = config.run_time_comparison.clone();
      self.segment_comparison_display = config.segment_comparison.clone();
      self.update_comparisons();
    }

    let has_run_time_comparison = config.run_time_comparison != ComparisonDisplay::Disabled;
    let has_segment_comparison = config.segment_comparison != ComparisonDisplay::Disabled;
    let column_count = 2 + (if has_run_time_comparison { 1 } else { 0 }) + (if has_segment_comparison { 2 } else { 0 });

    match (&config.run_time_comparison, &config.segment_comparison) {
      (ComparisonDisplay::Disabled, ComparisonDisplay::Disabled) => 2,
      (ComparisonDisplay::Disabled, _) => 4,
      (_, ComparisonDisplay::Disabled) => 3,
      _ => 5,
    };
    let flags =
      TableFlags::BORDERS_INNER_H | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_PROP | TableFlags::SCROLL_Y;
    if let Some(_table_token) = ui.begin_table_with_flags("splits", column_count, flags) {
      ui.table_setup_scroll_freeze(0, 1);

      let should_auto_scroll = if let Some(auto_scroll_after) = config.auto_scroll_after {
        if (ui.scroll_y() - self.last_scroll_y).abs() > 1. {
          // cancel any in-progress auto scrolling if the user scrolled manually.
          self.scroll_animation = None;
          self.user_last_scroll_time = Some(Instant::now());
        }

        match self.user_last_scroll_time {
          None => self.current_segment_index != self.last_rendered_segment_index,
          Some(last_scroll) => {
            if last_scroll.elapsed().as_millis() >= auto_scroll_after as u128 {
              self.user_last_scroll_time = None;
              true
            } else {
              false
            }
          }
        }
      } else {
        false
      };
      self.last_rendered_segment_index = self.current_segment_index;

      ui.table_setup_column_with(TableColumnSetup {
        name: "Segment",
        flags: TableColumnFlags::WIDTH_STRETCH,
        ..Default::default()
      });

      ui.table_setup_column_with(TableColumnSetup {
        name: "Time",
        flags: TableColumnFlags::WIDTH_FIXED,
        ..Default::default()
      });

      if has_run_time_comparison {
        ui.table_setup_column_with(TableColumnSetup {
          name: "##best_time",
          flags: TableColumnFlags::WIDTH_FIXED,
          ..Default::default()
        });
      }

      if has_segment_comparison {
        ui.table_setup_column_with(TableColumnSetup {
          name: "Split",
          flags: TableColumnFlags::WIDTH_FIXED,
          ..Default::default()
        });

        ui.table_setup_column_with(TableColumnSetup {
          name: "##best_segment",
          flags: TableColumnFlags::WIDTH_FIXED,
          ..Default::default()
        });
      }

      ui.table_headers_row();

      let mut active_row_y = None;

      for (i, segment) in self.run.segments.iter().enumerate() {
        ui.table_next_row();

        ui.table_next_column();
        ui.text(&segment.name);

        if i < self.segment_times.len() {
          let (_, segment_time, run_time) = self.segment_times[i];

          ui.table_next_column();
          ui.text(format_time(run_time, true));

          if has_run_time_comparison {
            ui.table_next_column();
            if let Some(Some(comparison_time)) = self.run_time_comparisons.get(i) {
              let comparison_time = (run_time as i64 - *comparison_time as i64) as i32;
              render_delta(ui, comparison_time);
            }
          }

          if has_segment_comparison {
            ui.table_next_column();
            ui.text(format_time(segment_time, true));

            if let Some(Some(comparison_time)) = self.segment_comparisons.get(i) {
              let comparison_time = (segment_time as i64 - *comparison_time as i64) as i32;
              ui.table_next_column();
              render_delta(ui, comparison_time);
            } else {
              ui.table_next_column();
            }
          }
        } else if i == self.current_segment_index && is_active {
          active_row_y = Some(ui.cursor_pos()[1]);

          let run_time = instance_time.saturating_sub(self.start_time);

          ui.table_next_column();
          ui.text(format_time(run_time, true));

          if has_run_time_comparison {
            ui.table_next_column();
            if let Some(Some(comparison_time)) = self.run_time_comparisons.get(i) {
              let comparison_time = (run_time as i64 - *comparison_time as i64) as i32;
              render_delta(ui, comparison_time);
            }
          }
          if has_segment_comparison {
            let previous = self
              .segment_times
              .last()
              .map_or(self.start_time, |(timestamp, _, _)| *timestamp);

            let segment_time = instance_time.saturating_sub(previous);

            ui.table_next_column();
            ui.text(format_time(segment_time, true));

            if let Some(Some(comparison_time)) = self.segment_comparisons.get(i) {
              let comparison_time = (segment_time as i64 - *comparison_time as i64) as i32;
              ui.table_next_column();
              render_delta(ui, comparison_time);
            } else {
              ui.table_next_column();
            }
          }
        } else {
          ui.table_next_column();
          ui.text("-");

          if has_run_time_comparison {
            ui.table_next_column();
          }
          if has_segment_comparison {
            ui.table_next_column();
            ui.text("-");

            ui.table_next_column();
          }
        }
      }

      if should_auto_scroll && let Some(active_row_y) = active_row_y {
        // the frozen header height cancels out the height of the active row
        let scrollable_height = ui.window_size()[1];
        let target_y = (active_row_y - scrollable_height).clamp(0., ui.scroll_max_y());
        self.scroll_animation = Some(render::Animation::new(ui.scroll_y(), target_y));
      }

      if let Some(animation) = self.scroll_animation.as_mut() {
        // can only set the scroll_y after all rows are rendered so it doesn't get clamped
        self.last_scroll_y = animation.tick(ui.io().delta_time);
        ui.set_scroll_y(self.last_scroll_y);

        if animation.is_complete() {
          self.scroll_animation = None;
        }
      } else {
        self.last_scroll_y = ui.scroll_y();
      }
    }
  }

  fn update_comparisons(&mut self) {
    self.run_time_comparisons = match self.run_time_comparison_display {
      ComparisonDisplay::Disabled => vec![],
      ComparisonDisplay::All => {
        let mut min_times: Vec<Option<u32>> = vec![None; self.run.segments.len()];

        for attempt in self.history.get_all_attempts() {
          let mut total_time = 0;

          for (i, &split_time) in attempt.splits.iter().enumerate() {
            total_time += split_time;

            if let Some(min) = min_times.get_mut(i) {
              if let Some(min_time) = min {
                if total_time < *min_time {
                  *min = Some(total_time);
                }
              } else {
                *min = Some(total_time);
              }
            }
          }
        }
        min_times
      }
      ComparisonDisplay::OnlyBestAttempt => {
        if let Some(attempt) = self.history.get_best_overall_attempt() {
          attempt
            .splits
            .iter()
            .copied()
            .map(Some)
            .chain(std::iter::repeat(None))
            .take(self.run.segments.len())
            .collect()
        } else {
          vec![None; self.run.segments.len()]
        }
      }
      ComparisonDisplay::OnlyCompleted => {
        let mut min_times: Vec<Option<u32>> = vec![None; self.run.segments.len()];

        for attempt in self.history.get_best_completed_attempts() {
          let mut total_time = 0;

          for (i, &split_time) in attempt.splits.iter().enumerate() {
            total_time += split_time;

            if let Some(min) = min_times.get_mut(i) {
              if let Some(min_time) = min {
                if total_time < *min_time {
                  *min = Some(total_time);
                }
              } else {
                *min = Some(total_time);
              }
            }
          }
        }
        min_times
      }
    };

    self.segment_comparisons = match self.segment_comparison_display {
      ComparisonDisplay::Disabled => vec![],
      ComparisonDisplay::All => {
        let mut min_splits: Vec<Option<u32>> = vec![None; self.run.segments.len()];
        for attempt in self.history.get_all_attempts() {
          for (i, &time) in attempt.splits.iter().enumerate() {
            if let Some(min) = min_splits.get_mut(i) {
              if let Some(min_time) = min {
                if time < *min_time {
                  *min = Some(time);
                }
              } else {
                *min = Some(time);
              }
            }
          }
        }
        min_splits
      }
      ComparisonDisplay::OnlyBestAttempt => {
        if let Some(attempt) = self.history.get_best_overall_attempt() {
          attempt
            .splits
            .iter()
            .copied()
            .map(Some)
            .chain(std::iter::repeat(None))
            .take(self.run.segments.len())
            .collect()
        } else {
          vec![None; self.run.segments.len()]
        }
      }
      ComparisonDisplay::OnlyCompleted => {
        let mut min_splits: Vec<Option<u32>> = vec![None; self.run.segments.len()];

        for attempt in self.history.get_best_completed_attempts() {
          for (i, &time) in attempt.splits.iter().enumerate() {
            if let Some(min) = min_splits.get_mut(i) {
              if let Some(min_time) = min {
                if time < *min_time {
                  *min = Some(time);
                }
              } else {
                *min = Some(time);
              }
            }
          }
        }
        min_splits
      }
    };
  }
}

fn render_delta(ui: &imgui::Ui, delta_ms: i32) {
  let secs = delta_ms as f32 / 1000.;
  let text = format!("{secs:+.1}");

  if delta_ms > 0 {
    ui.text_colored([0.70, 0.15, 0.15, 1.], text);
  } else {
    ui.text_colored([0.15, 0.70, 0.15, 1.], text);
  }
}
