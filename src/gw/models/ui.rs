use bitflags::bitflags;

use crate::gw::models::{Array, skill::SkillId};

#[repr(C, packed)]
pub struct TooltipInfo {
  /* +000 */ bit_field: u32,
  /* +004 */ _unknown0: u32,
  /* +008 */ pub payload: *const u32,
  /* +00c */ tooltip_type: u32,
  /* +010 */ _unknown1: [u8; 0x8],
  /* +018 */
}

#[repr(C, packed)]
pub struct FramePosition {
  /* +000 */ flags: u32,
  /* +004 */ left: f32,
  /* +008 */ bottom: f32,
  /* +00c */ right: f32,
  /* +010 */ top: f32,
  /* +014 */ content_left: f32,
  /* +018 */ content_bottom: f32,
  /* +01c */ content_right: f32,
  /* +020 */ content_top: f32,
  /* +024 */ _unknown0: f32,
  /* +028 */ pub scale: f32,
  /* +02c */ pub viewport_width: f32,
  /* +030 */ pub viewport_height: f32,
  /* +034 */ pub screen_left: f32,
  /* +038 */ pub screen_bottom: f32,
  /* +03c */ pub screen_right: f32,
  /* +040 */ pub screen_top: f32,
  /* +044 */
}

#[repr(C, packed)]
pub struct FrameRelation {
  /* +000 */ parent: *const FrameRelation,
  /* +004 */ child_offset_id: usize,
  /* +008 */ _unknown0: u32,
  /* +00c */ pub frame_hash_id: u32,
  /* +010 */ children: [u32; 0x3],
  /* +01c */ siblings: [u32; 0x3],
  /* +028 */
}

bitflags! {
  #[repr(transparent)]
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
  pub struct FrameState: u32 {
    const IsCreated        = 1 << 0x02;
    const IsBeingDestroyed = 1 << 0x03;
    const IsDisabled       = 1 << 0x04;
    const IsHidden         = 1 << 0x09;
  }
}

#[repr(C, packed)]
pub struct Frame {
  /* +000 */ _unknown0: [u8; 0x8],
  /* +008 */ frame_layout: u32,
  /* +00c */ _unknown1: [u8; 0xc],
  /* +018 */ visibility_flags: u32,
  /* +01c */ _unknown2: u32,
  /* +020 */ frame_type: u32,
  /* +024 */ template_type: u32,
  /* +028 */ _unknown3: [u8; 0x80],
  /* +0a8 */ frame_callbacks: Array<usize>,
  /* +0b8 */ child_offset_id: u32,
  /* +0bc */ pub frame_id: u32,
  /* +0c0 */ _unknown4: [u8; 0x18],
  /* +0d8 */ pub position: FramePosition,
  /* +11c */ _unknown5: [u8; 0xc],
  /* +128 */ pub relation: FrameRelation,
  /* +150 */ _unknown6: [u8; 0x3c],
  /* +18c */ pub state: FrameState,
  /* +190 */ _unknown7: [u8; 0x1c],
  /* +1ac */ tooltip_info: *const TooltipInfo,
  /* +1b0 */ _unknown8: [u8; 0x18],
  /* +1c8 */
}

impl TooltipInfo {
  pub fn is_item(&self) -> bool {
    // 0x8 is used for item, attribute, title tooltips and more.
    // Item tooltip has 2 item_id values, second is always 0xff
    self.tooltip_type == 0x8 && unsafe { self.payload.add(1).read_unaligned() } == 0xff
  }

  pub fn is_skill(&self) -> bool {
    self.tooltip_type == 0x14
  }

  pub fn is_weapon_set(&self) -> bool {
    self.tooltip_type == 0xc
  }
}

pub fn get_tooltip_item_id(tooltip: *const TooltipInfo) -> Option<u32> {
  if tooltip.is_null() {
    return None;
  }

  let tooltip_type = unsafe { (&raw const (*tooltip).tooltip_type).read_unaligned() };
  let payload = unsafe { (&raw const (*tooltip).payload).read_unaligned() };
  if payload.is_null() {
    return None;
  }

  if tooltip_type == 0x8 && unsafe { payload.add(1).read_unaligned() } == 0xff {
    let item_id = unsafe { payload.read_unaligned() };
    Some(item_id)
  } else {
    None
  }
}

#[expect(unused)]
pub fn get_tooltip_skill_id(tooltip: *const TooltipInfo) -> Option<SkillId> {
  if tooltip.is_null() {
    return None;
  }

  let tooltip_type = unsafe { (&raw const (*tooltip).tooltip_type).read_unaligned() };
  if tooltip_type == 0x14 {
    let payload = unsafe { (&raw const (*tooltip).payload).read_unaligned() };
    let skill_id = unsafe { payload.read_unaligned() };
    SkillId::from_repr(skill_id)
  } else {
    None
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_struct_sizes() {
    assert_eq!(std::mem::size_of::<TooltipInfo>(), 0x18);
    assert_eq!(std::mem::size_of::<FramePosition>(), 0x44);
    assert_eq!(std::mem::size_of::<FrameRelation>(), 0x28);
    assert_eq!(std::mem::size_of::<Frame>(), 0x1c8);
  }
}
