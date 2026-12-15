use crate::{
  gw::{models::Array, scan::Scanner},
  parallel, pattern,
};
use anyhow::{Context, Result};

pub struct Frame {
  frame_array_ptr: usize,
  #[expect(unused)]
  send_frame_ui_message_fn: usize,
  create_hash_fn: unsafe extern "cdecl" fn(value: *const u16, seed: i32) -> u32,
  pub destroy_frame_ui_message_id: usize,
}

impl Frame {
  pub fn get_frame_by_label(&self, label: &str) -> *const super::models::ui::Frame {
    let hash_id = self.create_hash(label);
    if hash_id == 0 {
      return std::ptr::null();
    }

    let frames = unsafe { (self.frame_array_ptr as *const Array<*const super::models::ui::Frame>).read_unaligned() };

    for frame in frames.into_iter() {
      if frame.is_null() || (frame as usize) == 0xffffffff {
        continue;
      }

      let frame_hash_id = unsafe { (&raw const (*frame).relation.frame_hash_id).read_unaligned() };
      if frame_hash_id == hash_id {
        return frame;
      }
    }

    std::ptr::null()
  }

  fn create_hash(&self, label: &str) -> u32 {
    let buffer = label.encode_utf16().collect::<Vec<_>>();
    unsafe { (self.create_hash_fn)(buffer.as_ptr(), -1) }
  }
}

pub fn init(scanner: &Scanner) -> Result<Frame> {
  let (frame_array_ptr, send_frame_ui_message_fn, create_hash_fn, destroy_frame_ui_message_id) = parallel![
    || find_frame_array_pointer(scanner).context("Could not find frame_array pointer."),
    || find_send_frame_ui_message_function(scanner).context("Could not find send_frame_ui_message function."),
    || find_create_hash_function(scanner).context("Could not find create_hash function."),
    || find_destroy_frame_ui_message_id(scanner).context("Could not find destroy_frame ui message id."),
  ]?;

  Ok(Frame {
    frame_array_ptr,
    send_frame_ui_message_fn,
    create_hash_fn: unsafe { std::mem::transmute(create_hash_fn) },
    destroy_frame_ui_message_id,
  })
}

fn find_frame_array_pointer(scanner: &Scanner) -> Result<usize> {
  let address = scanner.scan_for_assertion(Some(r"P:\Code\Engine\Frame\FrMsg.cpp"), Some(r"frame"))?;

  let pattern = pattern![
    0xb9, ?, ?, ?, ?, // MOV ECX, frame_array_ptr
    0xe8,             // CALL ...
  ];

  let address = scanner.scan_back_from(&pattern, address)? + 1;
  let frame_array_ptr = unsafe { (address as *const usize).read_unaligned() };
  log::debug!("Scanned frame_array_ptr: 0x{:08X}", frame_array_ptr);

  Ok(frame_array_ptr)
}

fn find_send_frame_ui_message_function(scanner: &Scanner) -> Result<usize> {
  let address = scanner.scan_for_assertion(Some(r"P:\Code\Engine\Frame\FrRelation.cpp"), Some(r"testNode"))?;

  let pattern = pattern![
    0x6a, 0x00,          // PUSH 0x0
    0x6a, 0x01,          // PUSH 0x1
    0x6a, 0x02,          // PUSH 0x2
    0x8d, ?, ?, ?, ?, ?, // LEA ECX, [... + ...]
    0xe8,                // CALL send_frame_ui_message_function
  ];
  let address = scanner.scan_from(&pattern, address)? + pattern.len() - 1;
  let send_frame_ui_message_function = scanner.follow_call(address)?;
  log::debug!(
    "Scanned send_frame_ui_message_function: 0x{:08X}",
    send_frame_ui_message_function
  );

  Ok(send_frame_ui_message_function)
}

fn find_create_hash_function(scanner: &Scanner) -> Result<usize> {
  let address = scanner.scan_for_assertion(
    Some(r"P:\Code\Engine\Frame\FrRelation.cpp"),
    Some(r"m_keyCode.m_parent || !s_codeTable.Head()"),
  )?;

  let address = scanner.scan_back_to_function_start(address)?;

  let pattern = pattern![
    0xe8, ?, ?, ?, ?, // CALL create_hash_fn
    0x83, 0xc4, 0x08, // ADD ESP, 0x8
  ];

  let address = scanner.scan_from(&pattern, address)?;
  let create_hash_fn = scanner.follow_call(address)?;
  log::debug!("Scanned create_hash_fn: 0x{:08X}", create_hash_fn);

  Ok(create_hash_fn)
}

fn find_destroy_frame_ui_message_id(_scanner: &Scanner) -> Result<usize> {
  Ok(0xb)
}
