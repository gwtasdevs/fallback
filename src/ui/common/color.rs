use serde::{Deserialize, Deserializer, Serializer, de::Error};

use crate::ui::common::hex_to_color;

pub fn serialize<S>(color: &[f32; 4], serializer: S) -> Result<S::Ok, S::Error>
where
  S: Serializer,
{
  let red = if color[0].is_nan() { 0. } else { color[0] };
  let green = if color[1].is_nan() { 0. } else { color[1] };
  let blue = if color[2].is_nan() { 0. } else { color[2] };
  let alpha = if color[3].is_nan() { 0. } else { color[3] };

  let red = (red * 255.).round().clamp(0., 255.) as u8;
  let green = (green * 255.).round().clamp(0., 255.) as u8;
  let blue = (blue * 255.).round().clamp(0., 255.) as u8;
  let alpha = (alpha * 255.).round().clamp(0., 255.) as u8;
  serializer.serialize_str(&format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}"))
}

pub fn deserialize<'de, D>(deserializer: D) -> Result<[f32; 4], D::Error>
where
  D: Deserializer<'de>,
{
  let value = String::deserialize(deserializer)?;
  let hex = value
    .strip_prefix('#')
    .or_else(|| value.strip_prefix("0x"))
    .unwrap_or(&value);

  let (rgb, alpha) = match hex.len() {
    6 => (u32::from_str_radix(hex, 16).map_err(D::Error::custom)?, 0xFF),
    8 => {
      let value = u32::from_str_radix(hex, 16).map_err(D::Error::custom)?;
      (value >> 8, value & 0xFF)
    }
    _ => return Err(D::Error::custom("color must be a 6 or 8 digit hex code")),
  };

  let [red, green, blue] = hex_to_color(rgb);
  Ok([red, green, blue, (alpha as f32 / 255.).clamp(0., 1.)])
}
