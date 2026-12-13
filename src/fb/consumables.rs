use tokio::sync::mpsc::UnboundedSender;

use crate::fb::{ApiMessage, models};

#[derive(Clone)]
pub enum ConsumablesApiMessage {
  Arm,
  Disarm,
  EnableById(models::ConsumableId),
  DisableById(models::ConsumableId),
}

pub struct Consumables {
  sender: UnboundedSender<ApiMessage>,
}

impl Consumables {
  pub fn new(sender: UnboundedSender<ApiMessage>) -> Self {
    Self { sender }
  }

  pub fn arm(&self) {
    self.send(ConsumablesApiMessage::Arm);
  }

  pub fn disarm(&self) {
    self.send(ConsumablesApiMessage::Disarm);
  }

  pub fn enable_by_id(&self, consumable_id: models::ConsumableId) {
    self.send(ConsumablesApiMessage::EnableById(consumable_id));
  }

  pub fn disable_by_id(&self, consumable_id: models::ConsumableId) {
    self.send(ConsumablesApiMessage::DisableById(consumable_id));
  }

  fn send(&self, message: ConsumablesApiMessage) {
    if let Err(err) = self.sender.send(ApiMessage::Consumables(message)) {
      log::error!("No receiver for message: {}", err);
    }
  }
}
