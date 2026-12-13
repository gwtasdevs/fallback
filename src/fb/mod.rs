use compass::Compass;
use consumables::Consumables;
use tokio::sync::mpsc::UnboundedSender;

pub mod compass;
pub mod consumables;
pub mod models;

pub enum ApiMessage {
  Compass(compass::CompassApiMessage),
  Consumables(consumables::ConsumablesApiMessage),
}

pub struct Fb {
  pub compass: compass::Compass,
  pub consumables: consumables::Consumables,
}

impl Fb {
  pub fn new(sender: UnboundedSender<ApiMessage>) -> Self {
    Self {
      compass: Compass::new(sender.clone()),
      consumables: Consumables::new(sender.clone()),
    }
  }
}
