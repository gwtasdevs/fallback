use tokio::sync::mpsc::UnboundedSender;

use crate::fb::{ApiMessage, models};

#[derive(Clone)]
pub enum ConsumablesApiMessage {
  Enable,
  Disable,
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

  pub fn enable(&self) {
    self.send(ConsumablesApiMessage::Enable);
  }

  pub fn disable(&self) {
    self.send(ConsumablesApiMessage::Disable);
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
