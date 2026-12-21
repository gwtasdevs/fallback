use std::path::PathBuf;

use anyhow::Result;

use crate::ui::common::lua;

use super::SplitRun;

pub struct SplitGroup {
  pub enabled: bool,
  pub name: String,
  pub path: PathBuf,
  pub when: Option<mlua::Function>,
  pub child_groups: Vec<SplitGroup>,
  pub child_runs: Vec<SplitRun>,
}

impl SplitGroup {
  const ROOT_NAME: &str = "group";
  #[expect(unused)]
  const FIELD_NAMES: [&str; 2] = ["enabled", "name"];

  pub fn new(lua: mlua::Lua, path: PathBuf, is_root: bool) -> Self {
    let mut enabled = true;
    let mut child_groups = vec![];
    let mut child_runs = vec![];

    if let Ok(entries) = std::fs::read_dir(&path) {
      for entry in entries {
        if let Ok(entry) = entry
          && let Ok(file_type) = entry.file_type()
        {
          if file_type.is_dir() {
            child_groups.push(Self::new(lua.clone(), entry.path(), false));
          } else {
            let entry_file_name = entry.file_name();
            if entry_file_name.to_string_lossy().ends_with(".lua")
              && entry_file_name != "_meta.lua"
              && entry_file_name != "_.lua"
            {
              child_runs.push(SplitRun::new(lua.clone(), entry.path()));
            }
          }
        }
      }
    } else {
      enabled = false;
    }

    child_groups.sort_by(|a, b| a.name.cmp(&b.name));
    child_runs.sort_by(|a, b| a.name.cmp(&b.name));

    let name = if is_root {
      "Splits".to_string()
    } else {
      path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or("<unnamed>".to_string())
    };
    let group_file_path = path.join("_.lua");

    if let Ok(code) = std::fs::read_to_string(&group_file_path) {
      if let Ok(env) = lua::execute_script(&lua, &group_file_path, &code) {
        if let Ok(table) = env.get::<mlua::Table>(Self::ROOT_NAME) {
          match Self::from_table(&table, path.clone(), name.clone()) {
            Ok(mut group) => {
              group.child_groups = child_groups;
              group.child_runs = child_runs;
              return group;
            }
            Err(err) => log::error!(
              "Couldn't parse '{}' definition in split group {:?}: {}",
              Self::ROOT_NAME,
              path,
              err
            ),
          }
        } else {
          log::error!(
            "Couldn't find '{}' definition in split group: {:?}",
            Self::ROOT_NAME,
            path
          );
        }
      } else {
        log::error!("Couldn't load split group: {:?}", path);
      }
    }

    Self {
      enabled,
      name,
      path,
      when: None,
      child_groups,
      child_runs,
    }
  }

  fn from_table(table: &mlua::Table, path: PathBuf, name: String) -> Result<Self> {
    let enabled = table.get::<Option<bool>>("enabled")?.unwrap_or(true);
    let name = table.get::<Option<String>>("name")?.unwrap_or(name);
    let when = table.get::<Option<mlua::Function>>("when")?;

    Ok(Self {
      enabled,
      name,
      path,
      when,
      child_groups: vec![],
      child_runs: vec![],
    })
  }

  pub fn find_active_run(&self) -> Option<&SplitRun> {
    if !self.enabled {
      return None;
    }

    if let Some(when) = self.when.as_ref() {
      match when.call::<bool>(()) {
        Ok(true) => {}
        Ok(false) => {
          return None;
        }
        Err(err) => {
          log::error!(
            "Error evaluating 'when' condition for split group {:?}: {}",
            self.path,
            err
          );
          return None;
        }
      }
    }

    for run in &self.child_runs {
      if run.enabled
        && let Some(when) = run.when.as_ref()
      {
        match when.call::<bool>(()) {
          Ok(true) => return Some(run),
          Ok(false) => continue,
          Err(err) => log::error!(
            "Error evaluating 'when' condition for split run {:?}: {}",
            run.path,
            err
          ),
        }
      }
    }

    for group in &self.child_groups {
      if let Some(run) = group.find_active_run() {
        return Some(run);
      }
    }

    None
  }
}
