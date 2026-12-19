#[repr(C, packed)]
pub struct DxContext {
  /* +0000 */ _unknown0: [u8; 0x170],
  /* +0170 */ gpu_name: [u16; 0x20],
  /* +0190 */ _unknown1: [u8; 0x8],
  /* +0198 */ device: *const usize,
  /* +019c */ _unknown2: [u8; 0xc],
  /* +01a8 */ frame_count: usize,
  /* +01ac */ _unknown3: [u8; 0xb78],
  /* +0d24 */ pub viewport_width: u32,
  /* +0d28 */ pub viewport_height: u32,
  /* +0d2c */ _unknown4: [u8; 0x94],
  /* +0dc0 */ window_width: u32,
  /* +0dc4 */ window_height: u32,
  /* +0dc8 */ _unknown5: [u8; 0x3b8],
  /* +1180 */
}
