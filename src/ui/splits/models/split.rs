use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Result, bail};

use crate::{
  ui::common::lua::{self, update_lua_values},
  utils::write_file,
};

use super::SplitLeg;

pub struct Split {
  pub enabled: bool,
  pub name: String,
  pub path: PathBuf,
  pub splits: Vec<SplitLeg>,
  pub when: Option<mlua::Function>,
  _lua: Arc<mlua::Lua>,
}

impl Split {
  const ROOT_NAME: &str = "split";
  const FIELD_NAMES: [&str; 2] = ["enabled", "name"];

  pub fn new(lua: Arc<mlua::Lua>, path: PathBuf) -> Self {
    let name = path
      .file_stem()
      .map(|name| name.to_string_lossy().to_string())
      .unwrap_or("<unnamed>".to_string());

    if let Ok(code) = std::fs::read_to_string(&path) {
      if let Ok(env) = lua::execute_script(&lua, &path, &code) {
        if let Ok(table) = env.get::<mlua::Table>(Self::ROOT_NAME) {
          match Self::from_table(lua.clone(), &table, path.clone(), name.clone()) {
            Ok(split) => {
              return split;
            }
            Err(err) => log::error!(
              "Couldn't parse '{}' definition for split: {:?}\n {}",
              Self::ROOT_NAME,
              path,
              err
            ),
          }
        } else {
          log::error!("Couldn't find '{}' definition for split: {:?}", Self::ROOT_NAME, path);
        }
      } else {
        log::error!("Couldn't load script for split: {:?}", path);
      }
    }

    Self {
      enabled: false,
      name,
      path,
      splits: vec![],
      when: None,
      _lua: lua,
    }
  }

  fn from_table(lua: Arc<mlua::Lua>, table: &mlua::Table, path: PathBuf, name: String) -> Result<Self> {
    let enabled = table.get::<Option<bool>>("enabled")?.unwrap_or(true);
    let name = table.get::<Option<String>>("name")?.unwrap_or(name);
    let splits = table.get::<Option<Vec<SplitLeg>>>("splits")?.unwrap_or(vec![]);
    let when = table.get::<Option<mlua::Function>>("when")?;

    Ok(Self {
      enabled,
      name,
      path,
      splits,
      when,
      _lua: lua,
    })
  }

  #[expect(unused)]
  pub fn update_on_disk(&self) -> Result<()> {
    let contents = std::fs::read_to_string(&self.path)?;

    let updated_contents = update_lua_values(contents, Self::ROOT_NAME, &Self::FIELD_NAMES, |field_name| {
      match field_name {
        // TODO: omit fields that have default values
        "enabled" => Ok(if self.enabled { "true" } else { "false" }.to_owned()),
        "name" => Ok(format!(r#""{}""#, self.name)),
        _ => bail!("Invalid field name '{}'.", field_name),
      }
    })?;

    write_file(&self.path, updated_contents)?;

    Ok(())
  }
}
