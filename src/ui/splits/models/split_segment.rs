use indoc::indoc;

#[derive(Clone)]
pub struct SplitSegment {
  pub name: String,
  pub done: Option<mlua::Function>,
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

    Ok(Self {
      name: table.get("name")?,
      done: table.get("done")?,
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
        }}
        "#
      ),
      name = self.name,
      done = self
        .done
        .as_ref()
        .and_then(|function| function.info().source)
        .unwrap_or("nil".to_string()),
    )
  }
}
