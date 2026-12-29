use std::{
  path::Path,
  sync::{Arc, LazyLock, Mutex},
};

use anyhow::{Result, anyhow};
use indoc::indoc;
use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator};

use crate::{fb::Fb, gw::Gw};

mod annotations;
mod fb;
mod gw;
pub mod lua_macros;
mod models;

static LUA_PARSER: LazyLock<Mutex<Parser>> = LazyLock::new(|| {
  let mut parser = Parser::new();
  if let Err(err) = parser.set_language(&tree_sitter_lua::LANGUAGE.into()) {
    log::error!("Error creating Lua parser: {}", err);
  }

  Mutex::new(parser)
});
static ROOT_QUERY: LazyLock<Query> = LazyLock::new(|| {
  const QUERY: &str = indoc!(
    r#"
    (chunk
      (assignment_statement
        (variable_list (identifier) @table_name)
        operator: "="
        (expression_list (table_constructor) @table_node)
      )
    )
    "#
  );
  match Query::new(&tree_sitter_lua::LANGUAGE.into(), QUERY) {
    Ok(query) => query,
    Err(err) => {
      log::error!("Error creating Lua query: {}", err);
      panic!("Error creating Lua query");
    }
  }
});
static TABLE_QUERY: LazyLock<Query> = LazyLock::new(|| {
  const QUERY: &str = indoc!(
    r#"
    (field
      name: (identifier) @field_name
      value: (_) @field_value
    )
    "#
  );
  match Query::new(&tree_sitter_lua::LANGUAGE.into(), QUERY) {
    Ok(query) => query,
    Err(err) => {
      log::error!("Error creating Lua query: {}", err);
      panic!("Error creating Lua query");
    }
  }
});
static CURSOR: LazyLock<Mutex<QueryCursor>> = LazyLock::new(|| {
  let mut query = QueryCursor::new();
  query.set_max_start_depth(Some(1));
  Mutex::new(query)
});

pub fn init_lua(fb: Arc<Fb>, gw: Arc<Gw>) -> mlua::Lua {
  let _ = annotations::write_annotations();

  let lua = mlua::Lua::new();

  fb::init(&lua, fb).unwrap();
  gw::init(&lua, gw).unwrap();

  lua
}

pub fn execute_script(lua: &mlua::Lua, path: &Path, code: &str) -> Result<mlua::Table> {
  let globals = lua.globals();
  let env = lua.create_table()?;
  let meta = lua.create_table()?;
  meta.set("__index", globals)?;
  env.set_metatable(Some(meta))?;

  lua
    .load(code)
    .set_name(format!("@{}", path.display()))
    .set_environment(env.clone())
    .exec()?;

  Ok(env)
}

pub fn update_lua_values<F: Fn(&str) -> Result<String>>(
  mut contents: String,
  root_name: &str,
  field_names: &[&str],
  generate_update: F,
) -> Result<String> {
  // TODO: allow generate_update to return fields that should be omitted - and removed if they are already present.

  let mut parser = LUA_PARSER.lock().unwrap();
  parser.reset();
  let tree = parser.parse(&contents, None).ok_or(anyhow!("Could not parse file."))?;
  let contents_bytes = contents.as_bytes();

  let table_name_index = ROOT_QUERY
    .capture_index_for_name("table_name")
    .ok_or(anyhow!("Could not find 'table_name' in query."))?;
  let table_node_index = ROOT_QUERY
    .capture_index_for_name("table_node")
    .ok_or(anyhow!("Could not find 'table_node' in query."))?;
  let mut cursor = CURSOR.lock().map_err(|_| anyhow!("Could not acquire cursor lock."))?;
  let mut query_matches = cursor.matches(&ROOT_QUERY, tree.root_node(), contents_bytes);

  let mut updates: Vec<(core::ops::Range<usize>, String, String)> = vec![];

  if let Some(query_match) = query_matches.next()
    && query_match
      .nodes_for_capture_index(table_name_index)
      .last()
      .is_some_and(|node| node.utf8_text(contents_bytes) == Ok(root_name))
    && let Some(table_node) = query_match.nodes_for_capture_index(table_node_index).last()
  {
    let mut tree_cursor = table_node.walk();
    let first_field = table_node
      .children(&mut tree_cursor)
      .find(|child| child.kind() == "field");

    let indentation = first_field
      .map(|node| {
        let col = node.start_position().column;
        let indent_end = node.start_byte();
        let indent_start = indent_end - col;

        contents[indent_start..indent_end].to_string()
      })
      .unwrap_or("  ".to_string());

    let mut field_matches = cursor.matches(&TABLE_QUERY, table_node, contents.as_bytes());

    let field_name_index = TABLE_QUERY
      .capture_index_for_name("field_name")
      .ok_or(anyhow!("Could not find 'field_name' in query."))?;
    let field_value_index = TABLE_QUERY
      .capture_index_for_name("field_value")
      .ok_or(anyhow!("Could not find 'field value' in query."))?;

    while let Some(field_match) = field_matches.next() {
      if let Some(field_name) = field_match.nodes_for_capture_index(field_name_index).last()
        && let Some(field_value) = field_match.nodes_for_capture_index(field_value_index).last()
      {
        let field_name = field_name.utf8_text(contents_bytes)?;
        if !field_names.contains(&field_name) {
          continue;
        }

        let updated = format_update(generate_update(field_name)?, &indentation);
        updates.push((field_value.byte_range(), field_name.to_string(), updated));
      }
    }

    // append any nodes missing from the lua file
    let missing_fields: Vec<_> = field_names
      .iter()
      .filter(|&field_name| !updates.iter().any(|(_, name, _)| name == field_name))
      .collect();

    if !missing_fields.is_empty() {
      let penultimate_node = table_node
        .child(table_node.child_count() - 2)
        .ok_or(anyhow!("Could not find closing bracket of table node."))?;

      if penultimate_node.kind() == "field" {
        // the penultimate node is a field, so we need to add a field separator
        let pos = penultimate_node.end_byte();
        updates.push((pos..pos, "field_separator".to_string(), ",".to_string()));
      }

      let table_closing_bracket = table_node
        .child(table_node.child_count() - 1)
        .ok_or(anyhow!("Could not find closing bracket of table node."))?;

      let pos = table_closing_bracket.start_byte();
      for field_name in missing_fields {
        let updated = format_update(generate_update(field_name)?, &indentation);
        updates.push((
          pos..pos,
          field_name.to_string(),
          format!("{}{} = {},\n", indentation, field_name, updated),
        ));
      }
    }
  }

  updates.sort_by_key(|(range, _name, _text)| range.start);
  updates.reverse();
  for (range, _name, text) in updates {
    contents.replace_range(range, &text);
  }

  Ok(contents)
}

pub fn get_source_code(func: &mlua::Function) -> Option<String> {
  let info = func.info();
  if let (Some(src), Some(start), Some(end)) = (info.source, info.line_defined, info.last_line_defined)
    && let Some(path) = src.strip_prefix('@')
    && let Ok(file_text) = std::fs::read_to_string(path)
  {
    let mut lines = file_text
      .lines()
      .skip(start.saturating_sub(1))
      .take(end - start + 1)
      .collect::<Vec<_>>();

    if let Some(first_line) = lines.first_mut() {
      // remove anything that comes before "function"
      if let Some(start_pos) = first_line.find("function(")
        && let Some((_, remaining)) = first_line.split_at_checked(start_pos)
      {
        *first_line = remaining;
      }
    }

    if let Some(end_line) = lines.last_mut()
      && let Some(indent_pos) = end_line.find("end")
    {
      // remove anything that comes after "end" e.g. commas or comments
      if let Some((line, _)) = end_line.split_at_checked(indent_pos + 3) {
        *end_line = line;
      }

      // remove the whitespace indentation
      for line in lines.iter_mut().skip(1) {
        if let Some((whitespace, remaining)) = line.split_at_checked(indent_pos)
          && whitespace.trim().is_empty()
        {
          *line = remaining;
        }
      }
    }

    return Some(lines.join("\n"));
  }

  None
}

fn format_update(update: String, indentation: &str) -> String {
  update
    .trim()
    .lines()
    .enumerate()
    .map(|(i, line)| {
      if i == 0 {
        line.to_string()
      } else {
        format!("{}{}", indentation, line)
      }
    })
    .collect::<Vec<_>>()
    .join("\n")
}

#[cfg(test)]
mod tests {
  use anyhow::bail;

  use super::*;

  #[test]
  fn test_script_parse_and_update() {
    let contents = indoc!(
      r#"
      ---@type Script
      script = {
        name = "Test",
        triggers = {
          {
            type = "tick",
          },
        },
      }
    "#
    )
    .to_string();

    let result = update_lua_values(
      contents,
      "script",
      &["name", "throttle", "triggers"],
      |field_name| match field_name {
        "name" => Ok(r#""changed""#.to_string()),
        "throttle" => Ok(r#"nil"#.to_string()),
        "triggers" => Ok(
          indoc!(
            r#"
          {
            { type = "map", map_id = 1 }
          }
        "#
          )
          .to_string(),
        ),
        _ => bail!("Invalid field name {}", field_name),
      },
    );

    let expected = indoc!(
      r#"
      ---@type Script
      script = {
        name = "changed",
        triggers = {
          { type = "map", map_id = 1 }
        },
        throttle = nil,
      }
    "#
    );

    assert!(result.is_ok());
    assert_eq!(result.unwrap(), expected);
  }
}
