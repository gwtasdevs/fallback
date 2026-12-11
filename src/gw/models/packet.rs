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
