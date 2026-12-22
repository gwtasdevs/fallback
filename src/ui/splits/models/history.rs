use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::utils::{CONFIG_PATH, write_file};

#[derive(Serialize, Deserialize)]
pub struct Attempt {
  pub timestamp: Timestamp,
  pub splits: Vec<u32>,
}

#[derive(Serialize, Deserialize)]
pub struct Run {
  pub timestamp: Timestamp,
  pub lua: String,
  pub attempts: Vec<Attempt>,
}

#[derive(Serialize, Deserialize)]
pub struct Runs {
  pub runs: Vec<Run>,
}

pub struct History {
  runs: Runs,
  path: PathBuf,
}

impl History {
  pub fn load(run_path: &Path) -> Self {
    let Some(file_name) = run_path.file_stem() else {
      let path = CONFIG_PATH.join("splits/_attempts.yml");

      return Self {
        runs: Runs { runs: vec![] },
        path,
      };
    };

    let mut file_name = file_name.to_os_string();
    file_name.push("_attempts.yml");
    let path = run_path.with_file_name(file_name);

    if let Ok(data) = std::fs::read_to_string(&path) {
      if let Ok(runs) = serde_saphyr::from_str(&data) {
        return Self { runs, path };
      } else {
        log::error!("Couldn't load '{:?}', invalid yaml.", path);
      }
    }

    Self {
      runs: Runs { runs: vec![] },
      path,
    }
  }

  pub fn save_to_disk(&self) {
    if let Ok(data) = serde_saphyr::to_string(&self.runs) {
      if let Some(parent) = self.path.parent()
        && std::fs::create_dir_all(parent).is_err()
      {
        return;
      }

      let _ = write_file(&self.path, data);
    }
  }

  pub fn add(&mut self, lua: String, splits: Vec<u32>) {
    for run in self.runs.runs.iter_mut() {
      if run.lua == lua {
        run.attempts.push(Attempt {
          timestamp: Timestamp::now(),
          splits,
        });
        return;
      }
    }

    self.runs.runs.push(Run {
      timestamp: Timestamp::now(),
      attempts: vec![Attempt {
        timestamp: Timestamp::now(),
        splits,
      }],
      lua,
    });
  }

  pub fn get_best_overall_attempt(&self) -> Option<&Attempt> {
    if let Some(run) = self.runs.runs.last() {
      let max_completed_splits = run
        .attempts
        .iter()
        .map(|attempt| attempt.splits.len())
        .max()
        .unwrap_or(0);

      run
        .attempts
        .iter()
        .filter(|attempt| attempt.splits.len() >= max_completed_splits)
        .min_by_key(|attempt| attempt.splits.iter().sum::<u32>())
    } else {
      None
    }
  }

  pub fn get_best_completed_attempts(&self) -> Vec<&Attempt> {
    if let Some(run) = self.runs.runs.last() {
      let max_completed_splits = run
        .attempts
        .iter()
        .map(|attempt| attempt.splits.len())
        .max()
        .unwrap_or(0);

      run
        .attempts
        .iter()
        .filter(|attempt| attempt.splits.len() >= max_completed_splits)
        .collect()
    } else {
      vec![]
    }
  }

  pub fn get_all_attempts(&self) -> Vec<&Attempt> {
    if let Some(run) = self.runs.runs.last() {
      run.attempts.iter().collect()
    } else {
      vec![]
    }
  }
}
