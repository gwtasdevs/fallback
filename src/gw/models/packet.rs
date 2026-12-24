// TODO: find a way to scan for the packet headers? Not sure if that will be possible.
pub trait Packet {
  const HEADER: usize;
}

#[expect(dead_code)]
#[repr(C, packed)]
pub struct PingPacket {
  pub header: usize,
  pub ping: u32,
}

impl Packet for PingPacket {
  const HEADER: usize = 0xc;
}

#[repr(C, packed)]
pub struct PostProcessPacket {
  pub header: usize,
  pub level: u32,
  pub tint: u32,
}

impl Packet for PostProcessPacket {
  const HEADER: usize = 0x6b;
}

#[repr(C, packed)]
pub struct StartMapObjectAnimationPacket {
  pub header: usize,
  pub object_id: u32,
  pub animation_type: u32,
  pub animation_stage: u32,
}

impl Packet for StartMapObjectAnimationPacket {
  const HEADER: usize = 0x10e;
}

#[repr(C, packed)]
pub struct InstanceLoadFilePacket {
  pub header: usize,
  pub map_file_id: u32,
  pub spawn_point_x: f32,
  pub spawn_point_y: f32,
  pub spawn_point_z_plane: u32,
  pub _unknown0: [u8; 0x8],
}

impl Packet for InstanceLoadFilePacket {
  const HEADER: usize = 0x196;
}

#[repr(C, packed)]
pub struct DoAZoneCompletePacket {
  pub header: usize,
  pub message: [u16; 0x7a],
}

impl Packet for DoAZoneCompletePacket {
  const HEADER: usize = 0x1b0;
}
