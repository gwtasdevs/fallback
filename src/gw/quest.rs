use std::sync::Arc;

use anyhow::{Context, Result, anyhow};

use crate::{
  gw::{
    models::{self, contexts::QuestState},
    scan::Scanner,
    thread::Thread,
    ui::Ui,
  },
  parallel, pattern, read_ptr,
};

pub struct Quest {
  thread: Arc<Thread>,
  ui: Arc<Ui>,

  // get_quest_data_fn: unsafe extern "cdecl" fn(quest_id: u32, update_markers: bool),
  get_quest_info_fn: unsafe extern "cdecl" fn(quest_id: u32),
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
      let objectives = unsafe { (&raw const (*quest).encoded_objectives).read_unaligned() };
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
      let objectives = unsafe { (&raw const (*quest).encoded_objectives).read_unaligned() };
      if let Some(objectives) = self.ui.try_get_decoded_string(objectives)
        && let Some(objective) = objectives.split('{').find(|word| word.contains(objective_name))
      {
        return objective.starts_with("sc");
      }
    }

    false
  }

  pub fn request_quest_info(&self, quest_id: u32) {
    // let data_func = self.get_quest_data_fn;
    let info_func = self.get_quest_info_fn;

    self.thread.fire_and_forget(move || {
      unsafe {
        info_func(quest_id);
        // data_func(quest_id, false);
      };
    });
  }

  pub fn get_quests(&self) -> Vec<String> {
    let mut names = vec![];

    if let Some(quests) = read_ptr!(self.thread.get_game_context(), .world.quests) {
      for quest in quests.iter() {
        let name = unsafe { (&raw const (*quest).encoded_name).read_unaligned() };
        if let Some(name) = self.ui.try_get_decoded_string(name) {
          names.push(name);
        }
      }
    }

    names
  }

  fn get_quest_by_name(&self, name: &str) -> Option<*const models::contexts::Quest> {
    if let Some(quests) = read_ptr!(self.thread.get_game_context(), .world.quests) {
      for quest in quests.iter() {
        let quest_name = unsafe { (&raw const (*quest).encoded_name).read_unaligned() };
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

pub fn init(scanner: &Scanner, thread: Arc<Thread>, ui: Arc<Ui>) -> Result<Quest> {
  let get_quest_info_fn = parallel![
    // || find_get_quest_data_function(scanner).context("Could not find get_quest_data_fn function."),
    || find_get_quest_info_function(scanner).context("Could not find get_quest_info_fn function."),
  ]?;

  Ok(Quest {
    thread,
    ui,
    // get_quest_data_fn: unsafe { std::mem::transmute(get_quest_data_fn) },
    get_quest_info_fn: unsafe { std::mem::transmute(get_quest_info_fn) },
  })
}

// fn find_get_quest_data_function(scanner: &Scanner) -> Result<usize> {

//   let get_quest_data_fn = scanner.follow_call(address)?;
//   log::debug!("Scanned get_quest_data_fn: 0x{:08X}", get_quest_data_fn);

//   Ok(get_quest_data_fn)
// }

fn find_get_quest_info_function(scanner: &Scanner) -> Result<usize> {
  let addresses = scanner.scan_for_assertions(
    Some(r"P:\Code\Gw\Ui\Game\Quest\QuestChallenge.cpp"),
    Some(r"QUEST_TYPE_CHALLENGE == questTag.questType"),
  )?;

  #[rustfmt::skip]
  let pattern = pattern![
    0x5e,             // POP ESI
    0x5d,             // POP EBP
    0xc2, 0x04, 0x00, // RET 0x4
  ];

  let address = addresses
    .into_iter()
    .find(|address| scanner.scan_from_until(&pattern, *address, address + 0x30).is_err())
    .ok_or(anyhow!("No match found."))?;

  let address = scanner.scan_from(&pattern, address)?;

  let pattern = pattern![
    0xe8, ?, ?, ?, ?, // CALL get_quest_info_fn
    0x83, 0xc4, 0x04, // ADD ESP, 0x4
  ];

  let address = scanner.scan_back_from(&pattern, address)?;
  let get_quest_info_fn = scanner.follow_call(address)?;
  log::debug!("Scanned get_quest_info_fn: 0x{:08X}", get_quest_info_fn);

  Ok(get_quest_info_fn)
}
