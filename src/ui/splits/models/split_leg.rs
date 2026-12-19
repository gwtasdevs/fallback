use indoc::indoc;

pub struct SplitLeg {
  pub name: String,
  pub complete: Option<mlua::Function>,
}

impl mlua::FromLua for SplitLeg {
  fn from_lua(value: mlua::Value, _lua: &mlua::Lua) -> mlua::Result<Self> {
    let table = match value {
      mlua::Value::Table(table) => table,
      _ => {
        return Err(mlua::Error::FromLuaConversionError {
          from: value.type_name(),
          to: "SplitLeg".to_string(),
          message: Some("Table expected".to_string()),
        });
      }
    };

    Ok(Self {
      name: table.get("name")?,
      complete: table.get("complete")?,
    })
  }
}

impl SplitLeg {
  pub fn lua_format(&self) -> String {
    format!(
      indoc!(
        r#"
        {{
          name = "{name}",
          complete = {complete},
        }}
        "#
      ),
      name = self.name,
      complete = format_function(&self.complete),
    )
  }
}

fn format_function(function: &Option<mlua::Function>) -> String {
  function
    .as_ref()
    .and_then(|function| function.info().source)
    .unwrap_or("nil".to_string())
}
