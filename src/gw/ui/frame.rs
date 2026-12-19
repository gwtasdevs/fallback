use std::sync::Arc;

use anyhow::{Context, Result};

use crate::{
  gw::{models::Array, render::Render, scan::Scanner},
  parallel, pattern,
};

pub struct Frame {
  render: Arc<Render>,

  frame_array_ptr: usize,
  #[expect(unused)]
  send_frame_ui_message_fn: usize,
  get_child_frame_id_fn: unsafe extern "cdecl" fn(parent_frame_id: u32, offset: usize) -> u32,
  create_hash_fn: unsafe extern "cdecl" fn(value: *const u16, seed: i32) -> u32,
  pub destroy_frame_ui_message_id: usize,
  pub frame_message_0x13_ui_message_id: usize,
  pub render_frame_message_0x33_ui_message_id: usize,
  pub set_layout_ui_message_id: usize,
}

impl Frame {
  pub fn get_frame_by_id(&self, frame_id: u32) -> *const super::models::ui::Frame {
    let frames = unsafe { (self.frame_array_ptr as *const Array<*const super::models::ui::Frame>).read_unaligned() };
    if frame_id >= frames.size {
      return std::ptr::null();
    }

    frames
      .get(frame_id as usize)
      .filter(|&frame| self.is_frame_valid(frame))
      .unwrap_or(std::ptr::null())
  }

  pub fn get_frame_by_label(&self, label: &str) -> *const super::models::ui::Frame {
    let hash_id = self.create_hash(label);
    if hash_id == 0 {
      return std::ptr::null();
    }

    let frames = unsafe { (self.frame_array_ptr as *const Array<*const super::models::ui::Frame>).read_unaligned() };

    for frame in frames.into_iter() {
      if !self.is_frame_valid(frame) {
        continue;
      }

      let frame_hash_id = unsafe { (&raw const (*frame).relation.frame_hash_id).read_unaligned() };
      if frame_hash_id == hash_id {
        return frame;
      }
    }

    std::ptr::null()
  }

  pub fn get_child_frame(
    &self,
    parent: *const super::models::ui::Frame,
    offset: usize,
  ) -> *const super::models::ui::Frame {
    if parent.is_null() {
      return std::ptr::null();
    }

    let parent_frame_id = unsafe { (&raw const (*parent).frame_id).read_unaligned() };

    let id = unsafe { (self.get_child_frame_id_fn)(parent_frame_id, offset) };
    self.get_frame_by_id(id)
  }

  fn is_frame_valid(&self, frame: *const super::models::ui::Frame) -> bool {
    !frame.is_null() && (frame as usize) != 0xffffffff
  }

  pub fn get_frame_top_left_on_screen(&self, position: *const super::models::ui::FramePosition) -> (f32, f32) {
    if position.is_null() {
      return (0., 0.);
    }

    let screen_left = unsafe { (&raw const (*position).screen_left).read_unaligned() };
    let screen_top = unsafe { (&raw const (*position).screen_top).read_unaligned() };
    let viewport_height = unsafe { (&raw const (*position).viewport_height).read_unaligned() };

    let (scale_x, scale_y) = self.get_viewport_scale(position);

    (screen_left * scale_x, (viewport_height - screen_top) * scale_y)
  }

  pub fn get_size_on_screen(&self, position: *const super::models::ui::FramePosition) -> (f32, f32) {
    if position.is_null() {
      return (0., 0.);
    }

    let screen_left = unsafe { (&raw const (*position).screen_left).read_unaligned() };
    let screen_right = unsafe { (&raw const (*position).screen_right).read_unaligned() };
    let screen_top = unsafe { (&raw const (*position).screen_top).read_unaligned() };
    let screen_bottom = unsafe { (&raw const (*position).screen_bottom).read_unaligned() };

    let (scale_x, scale_y) = self.get_viewport_scale(position);

    (
      (screen_right - screen_left) * scale_x,
      (screen_top - screen_bottom) * scale_y,
    )
  }

  fn get_viewport_scale(&self, position: *const super::models::ui::FramePosition) -> (f32, f32) {
    if position.is_null() {
      return (0., 0.);
    }

    let viewport_width = unsafe { (&raw const (*position).viewport_width).read_unaligned() };
    let viewport_height = unsafe { (&raw const (*position).viewport_height).read_unaligned() };

    let (screen_width, screen_height) = self.render.get_viewport_size();
    let scale_x = screen_width as f32 / viewport_width;
    let scale_y = screen_height as f32 / viewport_height;

    (scale_x, scale_y)
  }

  fn create_hash(&self, label: &str) -> u32 {
    let mut buffer = label.encode_utf16().collect::<Vec<_>>();
    buffer.push(0);
    unsafe { (self.create_hash_fn)(buffer.as_ptr(), -1) }
  }
}

pub fn init(scanner: &Scanner, render: Arc<Render>) -> Result<Frame> {
  let (
    frame_array_ptr,
    send_frame_ui_message_fn,
    get_child_frame_id_fn,
    create_hash_fn,
    destroy_frame_ui_message_id,
    frame_message_0x13_ui_message_id,
    render_frame_message_0x33_ui_message_id,
    set_layout_ui_message_id,
  ) = parallel![
    || find_frame_array_pointer(scanner).context("Could not find frame_array pointer."),
    || find_send_frame_ui_message_function(scanner).context("Could not find send_frame_ui_message function."),
    || find_get_child_frame_id_function(scanner).context("Could not find get_child_frame_id function."),
    || find_create_hash_function(scanner).context("Could not find create_hash function."),
    || find_destroy_frame_ui_message_id(scanner).context("Could not find destroy_frame ui message id."),
    || find_frame_message_0x13_ui_message_id(scanner).context("Could not find frame_message_0x13 ui message id."),
    || find_render_frame_message_0x33_ui_message_id(scanner)
      .context("Could not find frame_message_0x13 ui message id."),
    || find_set_layout_ui_message_id(scanner).context("Could not find set_layout ui message id."),
  ]?;

  Ok(Frame {
    render,

    frame_array_ptr,
    send_frame_ui_message_fn,
    get_child_frame_id_fn: unsafe { std::mem::transmute(get_child_frame_id_fn) },
    create_hash_fn: unsafe { std::mem::transmute(create_hash_fn) },
    destroy_frame_ui_message_id,
    frame_message_0x13_ui_message_id,
    render_frame_message_0x33_ui_message_id,
    set_layout_ui_message_id,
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

fn find_get_child_frame_id_function(scanner: &Scanner) -> Result<usize> {
  let address = scanner.scan_for_assertion(Some(r"P:\Code\Engine\Controls\CtlView.cpp"), Some(r"pageId"))?;

  let pattern = pattern![
    0xe8, ?, ?, ?, ?, // CALL get_child_frame_id_fn
    0x83, 0xc4, 0x08, // ADD ESP, 0x8
  ];

  let address = scanner.scan_from(&pattern, address)?;
  let get_child_frame_id_fn = scanner.follow_call(address)?;
  log::debug!("Scanned get_child_frame_id_fn: 0x{:08X}", get_child_frame_id_fn);

  Ok(get_child_frame_id_fn)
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

fn find_frame_message_0x13_ui_message_id(_scanner: &Scanner) -> Result<usize> {
  Ok(0x13)
}

fn find_render_frame_message_0x33_ui_message_id(_scanner: &Scanner) -> Result<usize> {
  Ok(0x33)
}

fn find_set_layout_ui_message_id(_scanner: &Scanner) -> Result<usize> {
  Ok(0x37)
}
