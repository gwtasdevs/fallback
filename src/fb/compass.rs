use tokio::sync::broadcast::{Receiver, Sender, channel};

#[derive(Clone)]
pub enum CompassMessage {
  Enable,
  Disable,
}

pub struct Compass {
  sender: Sender<CompassMessage>,
}

impl Compass {
  pub fn new() -> Self {
    Self {
      sender: channel(super::CAPACITY).0,
    }
  }

  pub fn listen(&self) -> Receiver<CompassMessage> {
    self.sender.subscribe()
  }

  pub fn enable(&self) {
    self.send(CompassMessage::Enable);
  }

  pub fn disable(&self) {
    self.send(CompassMessage::Disable);
  }

  fn send(&self, message: CompassMessage) {
    if let Err(err) = self.sender.send(message) {
      log::error!("No receiver for message: {}", err);
    }
  }
}
