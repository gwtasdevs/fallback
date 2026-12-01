use compass::Compass;
use consumables::Consumables;

pub mod compass;
pub mod consumables;
pub mod models;

pub const CAPACITY: usize = 256;

pub struct Fb {
  pub compass: compass::Compass,
  pub consumables: consumables::Consumables,
}

impl Fb {
  pub fn new() -> Self {
    Self {
      compass: Compass::new(),
      consumables: Consumables::new(),
    }
  }
}
