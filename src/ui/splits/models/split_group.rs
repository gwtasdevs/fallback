use std::path::PathBuf;

use anyhow::Result;
use hudhook::imgui::{self, TreeNodeFlags};

use crate::ui::common::{
  lua::{self, update_lua_values},
  render,
};
use crate::utils::write_file;
use anyhow::bail;
use indoc::indoc;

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
  const ROOT_NAME: &str = "split_group";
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

  pub fn render(&self, ui: &imgui::Ui, is_root: bool) {
    if is_root {
      // ---------- child runs ----------
      {
        let _token = ui.push_id("runs");
        for (index, run) in self.child_runs.iter().enumerate() {
          let _id = ui.push_id_usize(index);
          run.render(ui);
        }
      }

      ui.spacing();
      ui.group(|| ui.separator());
      ui.spacing();

      // ---------- child groups ----------
      {
        let _token = ui.push_id("groups");
        for (index, group) in self.child_groups.iter().enumerate() {
          let _id = ui.push_id_usize(index);
          group.render(ui, false);
        }
      }

      return;
    }

    let mut enabled = None;
    let mut name = None;

    let start_pos = ui.cursor_pos();

    let item_spacing_x = unsafe { ui.style().item_spacing[0] };
    let checkbox_width = render::get_checkbox_width(ui);
    let x_offset = ui.content_region_avail()[0] - checkbox_width - item_spacing_x;

    if x_offset > 0. {
      ui.set_cursor_pos([start_pos[0] + x_offset, start_pos[1]]);
    }

    let mut updated_enabled = self.enabled;
    if ui.checkbox("##enabled", &mut updated_enabled) {
      enabled = Some(updated_enabled);
    }
    if ui.is_item_hovered() {
      ui.tooltip_text(if self.enabled {
        "Disable split group"
      } else {
        "Enable split group"
      });
    }

    ui.set_cursor_pos(start_pos);

    let tree = {
      let _token = ui.push_style_color(imgui::StyleColor::FrameBg, [1., 0., 0., 1.]);
      let tree = ui
        .tree_node_config(&self.name)
        .flags(TreeNodeFlags::FRAMED | TreeNodeFlags::OPEN_ON_ARROW | TreeNodeFlags::OPEN_ON_DOUBLE_CLICK)
        .push();
      if ui.is_item_hovered() {
        ui.tooltip_text(self.path.to_string_lossy());
      }

      tree
    };

    if let Some(_token) = tree {
      ui.indent();

      // ---------- name ----------
      if let Some(_table) = ui.begin_table("name", 2) {
        ui.table_next_row();
        ui.table_next_column();
        ui.text("Group Name:");

        ui.table_next_column();
        ui.set_next_item_width(-1.0);
        let mut updated_name = self.name.clone();
        if ui.input_text("##name", &mut updated_name).build() {
          name = Some(updated_name);
        }
      }

      // ---------- child runs ----------
      {
        let _token = ui.push_id("runs");
        for (index, run) in self.child_runs.iter().enumerate() {
          let _id = ui.push_id_usize(index);
          run.render(ui);
        }
      }

      ui.spacing();
      ui.group(|| ui.separator());
      ui.spacing();

      // ---------- child groups ----------
      {
        let _token = ui.push_id("groups");
        for (index, group) in self.child_groups.iter().enumerate() {
          let _id = ui.push_id_usize(index);
          group.render(ui, false);
        }
      }

      ui.unindent();
    }

    if enabled.is_some() || name.is_some() {
      let enabled = enabled.unwrap_or(self.enabled);
      let name = name.unwrap_or(self.name.clone());

      if let Err(err) = self.update_on_disk(enabled, name) {
        log::error!("Unable to save split group '{:?}': {}.", self.path, err);
      }
    }
  }

  fn update_on_disk(&self, enabled: bool, name: String) -> Result<()> {
    std::fs::create_dir_all(&self.path)?;
    let file_path = self.path.join("_.lua");

    let updated_contents = if let Ok(contents) = std::fs::read_to_string(&file_path) {
      Some(update_lua_values(
        contents,
        Self::ROOT_NAME,
        &Self::FIELD_NAMES,
        |field| match field {
          "enabled" => Ok(if enabled { "true" } else { "false" }.to_owned()),
          "name" => Ok(format!(r#""{}""#, name)),
          _ => bail!("Invalid field name '{field}'."),
        },
      )?)
    } else {
      let mut fields = vec![];
      if self
        .path
        .file_name()
        .map(|file_name| file_name.to_string_lossy() != name)
        .unwrap_or(true)
      {
        fields.push(format!(r#"  name = {},"#, name));
      }
      if !enabled {
        fields.push("  enabled = false,".to_string());
      }

      if fields.is_empty() {
        None
      } else {
        Some(format!(
          indoc!(
            r#"
            ---@type SplitGroup
            {root_name} = {{
            {fields}
            }}
            "#
          ),
          root_name = Self::ROOT_NAME,
          fields = fields.join("\n"),
        ))
      }
    };

    if let Some(updated_contents) = updated_contents {
      write_file(&file_path, updated_contents)?;
    }

    Ok(())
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
          Ok(false) => {
            log::debug!("false when for run {:?}", run.path);
          }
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
