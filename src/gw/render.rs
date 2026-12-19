use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::Result;
use windows::Win32::{
  Foundation::{FALSE, HWND, LPARAM, RECT, TRUE},
  System::Threading::GetCurrentProcessId,
  UI::WindowsAndMessaging::{EnumWindows, GetClassNameA, GetClientRect, GetWindowThreadProcessId},
};
use windows_core::BOOL;

use crate::{
  gw::{models::render::DxContext, scan::Scanner},
  parallel, pattern,
};

static RENDER_CONTEXT_PTR: AtomicUsize = AtomicUsize::new(0);

pub struct Render {
  // end_scene_fn: usize,
  // reset_fn: usize,
  gw_window_handle: usize,
}

impl Render {
  pub fn get_render_context(&self) -> *const DxContext {
    RENDER_CONTEXT_PTR.load(Ordering::Relaxed) as _
  }

  pub fn get_viewport_size(&self) -> (i32, i32) {
    let area = self.get_window_area();

    (area.right - area.left, area.bottom - area.top)
  }

  fn get_window_area(&self) -> RECT {
    let mut rect = RECT::default();
    let _ = unsafe { GetClientRect(HWND(self.gw_window_handle as *mut _), &mut rect) };

    rect
  }
}

// unsafe extern "cdecl" fn on_end_scene(ctx: *const DxContext, _unknown: usize) -> bool {
//   RENDER_CONTEXT_PTR.store(ctx as usize, Ordering::Relaxed);
//   false
// }

// unsafe extern "cdecl" fn on_reset(ctx: *const DxContext) -> bool {
//   RENDER_CONTEXT_PTR.store(ctx as usize, Ordering::Relaxed);
//   false
// }

pub fn init(_scanner: &Scanner) -> Result<Render> {
  let
    // (reset_fn, end_scene_fn),
    gw_window_handle
   = parallel![
    // || find_render_functions(scanner).context("Could not find reset or end_scene function."),
    find_window_handle
  ]?;

  // TODO: add hooks

  Ok(Render {
    // end_scene_fn,
    // reset_fn,
    gw_window_handle: gw_window_handle.0 as usize,
  })
}

fn find_window_handle() -> Result<HWND> {
  unsafe extern "system" fn find_game_window(window: HWND, result: LPARAM) -> BOOL {
    unsafe {
      let mut process_id = 0;
      GetWindowThreadProcessId(window, Some(&mut process_id));

      if process_id != GetCurrentProcessId() {
        return TRUE;
      }

      let mut buffer = [0u8; 256];
      let len = GetClassNameA(window, &mut buffer);
      let name = String::from_utf8_lossy(&buffer[..len as usize]);

      if name == "ArenaNet_Dx_Window_Class" {
        let result = result.0 as *mut HWND;
        *result = window;

        FALSE
      } else {
        TRUE
      }
    }
  }

  let mut window = HWND::default();
  let _ = unsafe { EnumWindows(Some(find_game_window), LPARAM(&mut window as *mut _ as _)) };

  Ok(window)
}

#[expect(unused)]
fn find_render_functions(scanner: &Scanner) -> Result<(usize, usize)> {
  let address = scanner.scan_for_assertion(
    Some(r"P:\Code\Engine\Gr\Dx9\Dx9Ddi.cpp"),
    Some(r"Encountered draw command outside of draw batch"),
  )?;
  let address = scanner.scan_back_to_function_start(address)?;

  let pattern = pattern![
    0x83, 0xf8, ?,          // CMP EAX, ...
    0x0f, 0x87, ?, ?, ?, ?, // JA ...
    0xff, 0x24, 0x85,       // JMP [switch_table + EAX*4]
  ];
  let address = scanner.scan_from(&pattern, address)? + pattern.len();
  let switch_table = unsafe { (address as *const *const usize).read_unaligned() };

  let address = unsafe { switch_table.add(0xd).read_unaligned() };
  let pattern = pattern![
    0xe8, ?, ?, ?, ?, // CALL ...
    0x83, 0xc4, 0x08, // ADD ESP, 0x8
  ];
  let address = scanner.scan_from(&pattern, address)?;
  let address = scanner.follow_call(address)?;
  let pattern = pattern![
    0xe8, ?, ?, ?, ?, // CALL reset_fn
    0x83, 0xc4, 0x04, // ADD ESP, 0x4
  ];
  let address = scanner.scan_from(&pattern, address)?;
  let reset_fn = scanner.follow_call(address)?;
  log::debug!("Scanned reset_fn: 0x{:08X}", reset_fn);

  let address = unsafe { switch_table.add(0xf).read_unaligned() };
  let pattern = pattern![
    0xe8, ?, ?, ?, ?, // CALL end_scene_fn
    0x83, 0xc4, 0x08, // ADD ESP, 0x8
  ];
  let address = scanner.scan_from(&pattern, address)?;
  let end_scene_fn = scanner.follow_call(address)?;
  log::debug!("Scanned end_scene_fn: 0x{:08X}", end_scene_fn);

  Ok((reset_fn, end_scene_fn))
}
