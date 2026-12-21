use std::sync::Arc;

use anyhow::Result;

use crate::{
  gw::{
    models::{self, contexts::QuestState},
    scan::Scanner,
    thread::Thread,
    ui::Ui,
  },
  read_ptr,
};

pub struct Quest {
  thread: Arc<Thread>,
  ui: Arc<Ui>,
}

impl Quest {
  pub fn is_started(&self, quest_name: &str) -> bool {
    self.get_quest_by_name(quest_name).is_some()
  }

  pub fn is_completed(&self, quest_name: &str) -> bool {
    if let Some(quest) = self.get_quest_by_name(quest_name) {
      let quest_state = unsafe { (&raw const (*quest).state).read_unaligned() };
      quest_state.contains(QuestState::IsCompleted)
    } else {
      false
    }
  }

  pub fn has_objective(&self, quest_name: &str, objective_name: &str) -> bool {
    if let Some(quest) = self.get_quest_by_name(quest_name) {
      let objectives = unsafe { (&raw const (*quest).objectives).read_unaligned() };
      if let Some(objectives) = self.ui.try_get_decoded_string(objectives)
        && objectives.split('{').any(|word| word.contains(objective_name))
      {
        return true;
      }
    }

    false
  }

  pub fn has_completed_objective(&self, quest_name: &str, objective_name: &str) -> bool {
    if let Some(quest) = self.get_quest_by_name(quest_name) {
      let objectives = unsafe { (&raw const (*quest).objectives).read_unaligned() };
      if let Some(objectives) = self.ui.try_get_decoded_string(objectives)
        && let Some(objective) = objectives.split('{').find(|word| word.contains(objective_name))
      {
        return objective.starts_with("sc");
      }
    }

    false
  }

  fn get_quest_by_name(&self, name: &str) -> Option<*const models::contexts::Quest> {
    if let Some(quests) = read_ptr!(self.thread.get_game_context(), .world.quests) {
      for quest in quests.iter() {
        let quest_name = unsafe { (&raw const (*quest).name).read_unaligned() };
        if let Some(quest_name) = self.ui.try_get_decoded_string(quest_name)
          && quest_name.contains(name)
        {
          return Some(quest);
        }
      }
    }

    None
  }
}

pub fn init(_scanner: &Scanner, thread: Arc<Thread>, ui: Arc<Ui>) -> Result<Quest> {
  Ok(Quest { thread, ui })
}
