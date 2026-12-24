use indoc::indoc;

use crate::ui::common::lua::get_source_code;

#[derive(Clone)]
pub struct SplitSegment {
  pub name: String,
  pub done: mlua::Function,
  done_source: String,
}

impl mlua::FromLua for SplitSegment {
  fn from_lua(value: mlua::Value, _lua: &mlua::Lua) -> mlua::Result<Self> {
    let table = match value {
      mlua::Value::Table(table) => table,
      _ => {
        return Err(mlua::Error::FromLuaConversionError {
          from: value.type_name(),
          to: "SplitSegment".to_string(),
          message: Some("Table expected".to_string()),
        });
      }
    };

    let name = table.get("name")?;
    let done = table.get::<mlua::Function>("done")?;
    let done_source = get_source_code(&done).unwrap_or("nil".to_string());

    Ok(Self {
      name,
      done,
      done_source,
    })
  }
}

impl SplitSegment {
  pub fn lua_format(&self) -> String {
    format!(
      indoc!(
        r#"
        {{
          name = "{name}",
          done = {done},
        }}"#
      ),
      name = self.name,
      done = self
        .done_source
        .lines()
        .enumerate()
        .map(|(i, line)| format!("{indent}{line}", indent = if i > 0 { "  " } else { "" }))
        .collect::<Vec<_>>()
        .join("\n"),
    )
  }
}
