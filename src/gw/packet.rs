use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, RwLock};

use anyhow::{Context, Result};
use uuid::Uuid;

use crate::gw::models::{self, Array};
use crate::gw::scan::Scanner;
use crate::gw::thread::Thread;
use crate::{parallel, pattern, read_ptr};

#[repr(C, packed)]
struct GameServerHandler {
  /* 0000 */ _unknown0: [u8; 0x8],
  /* 0008 */ pub game_server_codec: *const GameServerCodec,
  /* 000c */
}

#[repr(C, packed)]
struct GameServerCodec {
  /* 0000 */ _unknown0: [u8; 0xc],
  /* 000c */ ls_codec: *const usize,
  /* 0010 */ _unknown1: [u8; 0xc],
  /* 001c */ client_codec_array: [u32; 0x4],
  /* 002c */ pub handlers: Array<PacketReceivedHandler>,
  /* 003c */
}

#[repr(C, packed)]
struct PacketReceivedHandler {
  /* 0000 */ pub packet_template: *const usize,
  /* 0004 */ pub field_count: usize,
  /* 0008 */ pub handler_fn: unsafe extern "cdecl" fn(packet_ptr: usize) -> bool,
  /* 000c */
}

type PacketReceivedCallback = dyn Fn(usize) -> bool + Send + Sync;
type PacketReceivedHooks = HashMap<Uuid, Vec<Box<PacketReceivedCallback>>>;

static PACKET_RECEIVED_HOOKS: LazyLock<RwLock<HashMap<usize, PacketReceivedHooks>>> =
  LazyLock::new(|| RwLock::new(HashMap::new()));

static PACKET_RECEIVED_ORIGINAL_FNS: LazyLock<
  RwLock<HashMap<usize, unsafe extern "cdecl" fn(packet_ptr: usize) -> bool>>,
> = LazyLock::new(|| RwLock::new(HashMap::new()));

unsafe extern "cdecl" fn packet_received_handler(packet_ptr: usize) -> bool {
  if let Ok(hooks_by_packet_header) = PACKET_RECEIVED_HOOKS.read()
    && let Ok(original_fns) = PACKET_RECEIVED_ORIGINAL_FNS.read()
  {
    let header = unsafe { (packet_ptr as *const usize).read_unaligned() };
    if let Some(hooks_by_id) = hooks_by_packet_header.get(&header)
      && let Some(original_fn) = original_fns.get(&header)
    {
      let mut blocked = false;

      for hooks in hooks_by_id.values() {
        for hook in hooks.iter() {
          blocked |= hook(packet_ptr);
        }
      }

      if !blocked {
        return unsafe { original_fn(packet_ptr) };
      }
    }
  }

  true
}

fn hook_packet_received_handler(handlers_ptr: *const Array<PacketReceivedHandler>, header: usize) {
  if let Ok(mut original_fns) = PACKET_RECEIVED_ORIGINAL_FNS.write()
    && !original_fns.contains_key(&header)
  {
    let handlers = unsafe { handlers_ptr.read_unaligned() };
    let handler_ptr = handlers.get_ptr(header) as *mut PacketReceivedHandler;
    let handler_fn_ptr = unsafe { &raw mut (*handler_ptr).handler_fn };
    let original_fn = unsafe { handler_fn_ptr.read_unaligned() };

    original_fns.insert(header, original_fn);
    unsafe { *handler_fn_ptr = packet_received_handler };
  }
}

pub struct Packet {
  thread: Arc<Thread>,

  game_server_object_ptr: usize,
  packet_received_handlers_ptr: Arc<Mutex<usize>>,
  send_packet_fn: unsafe extern "cdecl" fn(game_server_object: usize, size: usize, packet: usize) -> (),
}

impl Drop for Packet {
  fn drop(&mut self) {
    if let Ok(mut hooks_by_packet_header) = PACKET_RECEIVED_HOOKS.write() {
      hooks_by_packet_header.clear();
    }

    if let Ok(mut original_fns) = PACKET_RECEIVED_ORIGINAL_FNS.write() {
      if let Ok(handlers_ptr) = self.packet_received_handlers_ptr.lock()
        && *handlers_ptr != 0
      {
        let handlers = unsafe { (*handlers_ptr as *const Array<PacketReceivedHandler>).read_unaligned() };

        for (header, original_fn) in original_fns.drain() {
          let handler_ptr = handlers.get_ptr(header) as *mut PacketReceivedHandler;
          let handler_fn_ptr = unsafe { &raw mut (*handler_ptr).handler_fn };
          unsafe { *handler_fn_ptr = original_fn };
        }
      } else {
        original_fns.clear();
      }
    }
  }
}

impl Packet {
  pub fn send_packet<T: Send + 'static>(&self, packet: T) {
    let func = self.send_packet_fn;
    let game_server_object_ptr = self.game_server_object_ptr;

    self.thread.fire_and_forget(move || {
      let game_server_object = unsafe { (game_server_object_ptr as *const usize).read_unaligned() };
      unsafe { func(game_server_object, size_of::<T>(), &raw const packet as usize) };
    });
  }

  pub fn send_sized_packet(&self, packet: Vec<usize>) {
    let func = self.send_packet_fn;
    let game_server_object_ptr = self.game_server_object_ptr;

    self.thread.fire_and_forget(move || unsafe {
      let game_server_object = (game_server_object_ptr as *const usize).read_unaligned();
      func(
        game_server_object,
        packet.len() * size_of::<usize>(),
        packet.as_ptr() as usize,
      );
    });
  }

  pub fn register_packet_received_hook<T>(
    &self,
    header: usize,
    func: impl Fn(*const T) -> bool + Send + Sync + 'static,
  ) -> Uuid
  where
    // F: Fn(*const T) -> bool + Send + Sync + 'static,
    T: models::packet::Packet,
  {
    let id = Uuid::new_v4();
    if let Ok(mut hooks_by_packet_header) = PACKET_RECEIVED_HOOKS.write() {
      let hooks_by_id = hooks_by_packet_header.entry(header).or_insert(HashMap::new());
      let hooks = hooks_by_id.entry(id).or_insert(vec![]);
      hooks.push(Box::new(move |packet| func(packet as *const T)));

      if let Ok(handlers_ptr) = self.packet_received_handlers_ptr.lock()
        && *handlers_ptr != 0
      {
        hook_packet_received_handler(*handlers_ptr as *const _, header);
      }
    }

    id
  }

  pub fn deregister_packet_received_hook(&self, header: usize, id: &Uuid) {
    if let Ok(mut hooks_by_packet_header) = PACKET_RECEIVED_HOOKS.write() {
      hooks_by_packet_header.entry(header).and_modify(|hooks_by_id| {
        hooks_by_id.remove(id);
      });
    }
  }
}

pub fn init(scanner: &Scanner, thread: Arc<Thread>) -> Result<Packet> {
  let (game_server_object_ptr, receive_packet_handlers_ptr, send_packet) = parallel![
    || find_game_server_object_ptr(scanner).context("Could not find game_server object."),
    || find_receive_packet_handlers_ptr(scanner).context("Could not find game_server_handlers pointer."),
    || find_send_packet_function(scanner).context("Could not find send_packet function."),
  ]?;

  let packet_received_handlers_ptr = Arc::new(Mutex::new(0));
  let packet_received_handlers_ptr_ref = packet_received_handlers_ptr.clone();

  thread.fire_and_forget(move || {
    let game_server_handler_ptr =
      unsafe { (receive_packet_handlers_ptr as *const *const GameServerHandler).read_unaligned() };

    if let Some(game_server_codec) = read_ptr!(game_server_handler_ptr, .game_server_codec) {
      let handlers = unsafe { &raw const (*game_server_codec).handlers };

      if let Ok(mut handlers_ptr) = packet_received_handlers_ptr_ref.lock() {
        *handlers_ptr = handlers as usize;

        if let Ok(hooks) = PACKET_RECEIVED_HOOKS.read() {
          for header in hooks.keys() {
            hook_packet_received_handler(handlers, *header);
          }
        }
      }
    }
  });

  Ok(Packet {
    thread,

    game_server_object_ptr,
    packet_received_handlers_ptr,
    send_packet_fn: unsafe { std::mem::transmute(send_packet) },
  })
}

fn find_game_server_object_ptr(scanner: &Scanner) -> Result<usize> {
  let address = scanner.scan_for_assertion(
    Some(r"P:\Code\Gw\Net\Cli\GcGameCmd.cpp"),
    Some(r"No valid case for switch variable 'code'"),
  )?;

  let pattern = pattern![
    0xa1, ?, ?, ?, ?, // MOV EAX, game_server_object_ptr
    0x85, 0xc0,       // TEST EAX, EAX
    0x74,             // JZ ...
  ];
  let address = scanner.scan_back_from(&pattern, address)? + 1;
  let game_server_object_ptr = unsafe { (address as *const usize).read_unaligned() };
  log::debug!("Scanned game_server_object_ptr: 0x{:08X}", game_server_object_ptr);

  Ok(game_server_object_ptr)
}

fn find_receive_packet_handlers_ptr(scanner: &Scanner) -> Result<usize> {
  let address = scanner.scan_for_assertion(
    Some(r"P:\Code\Net\Msg\MsgChannel.cpp"),
    Some(r"channel->GetRefCount() == 1"),
  )?;

  let address = scanner.scan_for_assertion_back_from(
    Some(r"P:\Code\Base\rtl\List.h"),
    Some(r"m_linkOffset != LINK_OFFSET_UNINIT"),
    address,
  )?;

  let pattern = pattern![
    0x81, ?, 0xdd, 0xdd, 0xdd, 0xdd, // CMP [...], 0xdddddddd
  ];

  let address = scanner.scan_back_from(&pattern, address)?;

  let byte = unsafe { ((address + 1) as *const u8).read_unaligned() };
  let byte = match byte {
    0x38 => Some(0x05), // EAX
    0x39 => Some(0x0d), // ECX
    0x3a => Some(0x15), // EDX
    0x3b => Some(0x1d), // EBX
    0x3e => Some(0x35), // ESI
    0x3f => Some(0x3d), // EDI
    _ => None,
  };

  let pattern = [Some(0x8b), byte]; // MOV [...], game_server_handler_ptr
  let address = scanner.scan_back_from(&pattern, address)? + 2;

  let game_server_handler_ptr = unsafe { (address as *const usize).read_unaligned() };
  log::debug!("Scanned game_server_handler_ptr: 0x{:08X}", game_server_handler_ptr);

  Ok(game_server_handler_ptr)
}

fn find_send_packet_function(scanner: &Scanner) -> Result<usize> {
  let address = scanner.scan_for_assertion(Some(r"P:\Code\Net\Msg\MsgConn.cpp"), Some(r"bytes >= sizeof(dword)"))?;
  let send_packet_function = scanner.scan_back_to_function_start(address)?;
  log::debug!("Scanned send_packet_function: 0x{:08X}", send_packet_function);

  Ok(send_packet_function)
}
