use tokio::sync::broadcast::{Receiver, Sender, channel};

use crate::fb::models;

#[derive(Clone)]
pub enum ConsumablesMessage {
  Enable(models::ConsumableId),
  Disable(models::ConsumableId),
}

pub struct Consumables {
  sender: Sender<ConsumablesMessage>,
}

impl Consumables {
  pub fn new() -> Self {
    Self {
      sender: channel(super::CAPACITY).0,
    }
  }

  pub fn listen(&self) -> Receiver<ConsumablesMessage> {
    self.sender.subscribe()
  }

  pub fn enable(&self, consumable_id: models::ConsumableId) {
    self.send(ConsumablesMessage::Enable(consumable_id));
  }

  pub fn disable(&self, consumable_id: models::ConsumableId) {
    self.send(ConsumablesMessage::Disable(consumable_id));
  }

  fn send(&self, message: ConsumablesMessage) {
    if let Err(err) = self.sender.send(message) {
      log::error!("No receiver for message: {}", err);
    }
  }
}
