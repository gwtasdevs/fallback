use tokio::sync::mpsc::UnboundedSender;

use crate::fb::ApiMessage;

#[derive(Clone)]
pub enum CompassApiMessage {
  Enable,
  Disable,
}

pub struct Compass {
  sender: UnboundedSender<ApiMessage>,
}

impl Compass {
  pub fn new(sender: UnboundedSender<ApiMessage>) -> Self {
    Self { sender }
  }

  pub fn enable(&self) {
    self.send(CompassApiMessage::Enable);
  }

  pub fn disable(&self) {
    self.send(CompassApiMessage::Disable);
  }

  fn send(&self, message: CompassApiMessage) {
    if let Err(err) = self.sender.send(ApiMessage::Compass(message)) {
      log::error!("No receiver for message: {}", err);
    }
  }
}
