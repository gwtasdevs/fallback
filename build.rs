use std::env;
use std::fs;
use std::path::Path;

fn collect_images(dir: &Path) -> std::io::Result<Vec<std::path::PathBuf>> {
  let valid_extensions = ["png"];
  let mut result = vec![];

  for entry in fs::read_dir(dir)?.flatten() {
    if entry.file_type()?.is_dir() {
      result.extend(collect_images(&entry.path())?);
    } else {
      let path = entry.path();
      if let Some(extension) = path.extension()
        && let Some(extension) = extension.to_str()
        && valid_extensions.contains(&extension)
      {
        result.push(path);
      }
    }
  }

  Ok(result)
}

fn main() {
  let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
  let assets_dir = Path::new(&manifest_dir).join("assets");
  println!("cargo::rerun-if-changed=assets");

  let out_dir = env::var("OUT_DIR").unwrap();
  let out_path = Path::new(&out_dir);

  let mut entries_code = String::new();

  let image_paths = collect_images(&assets_dir).unwrap();

  for path in image_paths {
    println!("cargo::rerun-if-changed={}", path.display());

    let img = image::open(&path)
      .unwrap_or_else(|e| panic!("Failed to decode {}: {e}", path.display()))
      .into_rgba8();
    let (width, height) = img.dimensions();

    let relative_path = path.strip_prefix(&assets_dir).unwrap();
    let asset_id = relative_path.to_str().unwrap().replace(r"\", "/");

    let rgba_filename = relative_path.with_extension("rgba");
    let rgba_path = out_path.join(&rgba_filename);
    if let Some(parent) = rgba_path.parent() {
      fs::create_dir_all(parent).unwrap();
    }
    if let Err(err) = fs::write(&rgba_path, img.as_raw()) {
      println!("cargo::warning={}{err}", rgba_path.display());
    }

    let rgba_filename = rgba_filename.to_str().unwrap().replace(r"\", "/");
    entries_code.push_str(&format!(
      r#"br"{asset_id}" => Some(ImageAsset {{
          data: include_bytes!(concat!(env!("OUT_DIR"), r"/{rgba_filename}")),
          width: {width},
          height: {height},
        }}),
      "#
    ));
  }

  let generated = format!(
    r#"pub struct ImageAsset {{
      pub data: &'static [u8],
      pub width: u32,
      pub height: u32,
    }}

    pub const fn get_image(asset_id: &str) -> Option<ImageAsset> {{
      match asset_id.as_bytes() {{
        {entries_code}
        _ => None,
      }}
    }}"#
  );

  fs::write(out_path.join("assets.rs"), generated).unwrap();
}
