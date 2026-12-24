use std::path::PathBuf;

use anyhow::{Result, bail};
use hudhook::imgui::{self, TreeNodeFlags};
use indoc::indoc;

use crate::{
  ui::common::{
    lua::{self, update_lua_values},
    render::{self, ButtonColor},
  },
  utils::{IS_VSCODE_INSTALLED, write_file},
};

use super::SplitSegment;

#[derive(Clone)]
pub struct SplitRun {
  pub enabled: bool,
  pub name: String,
  pub path: PathBuf,
  pub segments: Vec<SplitSegment>,
  pub when: Option<mlua::Function>,
}

impl SplitRun {
  const ROOT_NAME: &str = "split_run";
  const FIELD_NAMES: [&str; 2] = ["enabled", "name"];

  pub fn new(lua: mlua::Lua, path: PathBuf) -> Self {
    let name = path
      .file_stem()
      .map(|name| name.to_string_lossy().to_string())
      .unwrap_or("<unnamed>".to_string());

    if let Ok(code) = std::fs::read_to_string(&path) {
      if let Ok(env) = lua::execute_script(&lua, &path, &code) {
        if let Ok(table) = env.get::<mlua::Table>(Self::ROOT_NAME) {
          match Self::from_table(&table, path.clone(), name.clone()) {
            Ok(split) => {
              return split;
            }
            Err(err) => log::error!(
              "Couldn't parse '{}' definition for split run: {:?}\n {}",
              Self::ROOT_NAME,
              path,
              err
            ),
          }
        } else {
          log::error!(
            "Couldn't find '{}' definition for split run: {:?}",
            Self::ROOT_NAME,
            path
          );
        }
      } else {
        log::error!("Couldn't load script for split run: {:?}", path);
      }
    }

    Self {
      enabled: false,
      name,
      path,
      segments: vec![],
      when: None,
    }
  }

  fn from_table(table: &mlua::Table, path: PathBuf, name: String) -> Result<Self> {
    let enabled = table.get::<Option<bool>>("enabled")?.unwrap_or(true);
    let name = table.get::<Option<String>>("name")?.unwrap_or(name);
    let segments = table.get::<Option<Vec<SplitSegment>>>("segments")?.unwrap_or(vec![]);
    let when = table.get::<mlua::Function>("when")?;

    Ok(Self {
      enabled,
      name,
      path,
      segments,
      when: Some(when),
    })
  }

  pub fn format_lua_segments(&self) -> String {
    format!(
      indoc!(
        r#"
        segments = {{
        {}
        }}"#
      ),
      self
        .segments
        .iter()
        .map(|segment| format!(
          "{},",
          segment
            .lua_format()
            .lines()
            .map(|line| format!("  {line}"))
            .collect::<Vec<_>>()
            .join("\n")
        ))
        .collect::<Vec<_>>()
        .join("\n")
    )
  }

  pub fn render(&self, ui: &imgui::Ui) {
    let mut enabled = None;
    let mut name = None;

    let start_pos = ui.cursor_pos();

    let item_spacing_x = unsafe { ui.style().item_spacing[0] };
    let checkbox_width = crate::ui::common::render::get_checkbox_width(ui);
    let x_offset = ui.content_region_avail()[0] - checkbox_width - item_spacing_x;

    if x_offset > 0. {
      ui.set_cursor_pos([start_pos[0] + x_offset, start_pos[1]]);
    }

    let mut updated_enabled = self.enabled;
    if ui.checkbox("##enabled", &mut updated_enabled) {
      enabled = Some(updated_enabled);
    }
    if ui.is_item_hovered() {
      ui.tooltip_text(if self.enabled { "Disable run" } else { "Enable run" });
    }

    ui.set_cursor_pos(start_pos);
    let tree = ui
      .tree_node_config(&self.name)
      .flags(TreeNodeFlags::FRAMED | TreeNodeFlags::OPEN_ON_ARROW | TreeNodeFlags::OPEN_ON_DOUBLE_CLICK)
      .push();
    if ui.is_item_hovered() {
      ui.tooltip_text(self.path.to_string_lossy());
    }

    if let Some(_token) = tree {
      ui.indent();

      // ---------- name ----------
      let mut updated_name = self.name.clone();
      if ui.input_text("Run Name", &mut updated_name).build() {
        name = Some(updated_name);
      }

      // ---------- open file explorer ----------
      ui.same_line();
      if render::icon_button(ui, "\u{f07c}", "Open in file explorer", ButtonColor::None) {
        if let Some(parent) = self.path.parent() {
          crate::utils::open_in_file_explorer(parent);
        } else {
          log::error!(
            "Could not open file explorer for split run '{:?}' because the parent directory could not be found.",
            self.path
          );
        }
      }

      // ---------- open vscode ----------
      if *IS_VSCODE_INSTALLED {
        ui.same_line();
        if render::icon_button(ui, "\u{f044}", "Open in code editor", ButtonColor::None) {
          crate::utils::open_in_vscode(&self.path);
        }
      }

      for segment in &self.segments {
        ui.text(&segment.name);
      }

      ui.unindent();
    }

    if enabled.is_some() || name.is_some() {
      let enabled = enabled.unwrap_or(self.enabled);
      let name = name.unwrap_or(self.name.clone());

      if let Err(err) = self.update_on_disk(enabled, name) {
        log::error!("Unable to save split run '{:?}': {}.", self.path, err);
      }
    }
  }

  fn update_on_disk(&self, enabled: bool, name: String) -> Result<()> {
    let contents = std::fs::read_to_string(&self.path)?;

    let updated_contents = update_lua_values(contents, Self::ROOT_NAME, &Self::FIELD_NAMES, |field_name| {
      match field_name {
        // TODO: omit fields that have default values
        "enabled" => Ok(if enabled { "true" } else { "false" }.to_owned()),
        "name" => Ok(format!(r#""{}""#, name)),
        _ => bail!("Invalid field name '{}'.", field_name),
      }
    })?;

    write_file(&self.path, updated_contents)?;

    Ok(())
  }
}
