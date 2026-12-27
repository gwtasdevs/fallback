use std::{sync::Arc, time::Duration};

use crate::{
  gw::{Gw, models, player::EffectDuration},
  lua, lua_annotations, lua_consts, lua_enum, lua_func, read_ptr,
  ui::common::{
    lua::models::{
      self as lua_models,
      agent::{Agent, Gadget},
      item::Item,
    },
    utils,
  },
};

lua_enum!(models::agent::WeaponType, u8, "WeaponType");
lua_enum!(models::chat::ChatTextChannel, u32, "Channel");
lua_enum!(models::map::InstanceType, u32, "InstanceType");
lua_enum!(models::map::MapId, u32, "Map");
lua_enum!(models::player::AttributeId, u8, "Attribute");
lua_enum!(models::player::ProfessionId, u8, "Profession");
lua_enum!(models::player::TitleId, u32, "Title");
lua_enum!(models::skill::SkillId, u32, "Skill");

#[derive(Clone, Copy, strum::AsRefStr, strum::EnumIter, strum::FromRepr, strum::IntoStaticStr)]
#[repr(u32)]
pub enum Range {
  Touch = 144,
  Adjacent = 166,
  Nearby = 252,
  InTheArea = 322,
  HoS = 360,
  ChainAggro = 700,
  Aggro = 1012,
  Casting = 1248,
  Spirit = 3000,
  Compass = 5020,
}
lua_enum!(Range, u32, "Range");

lua_consts! {
  Door = {
    Urgoz = {
      #[doc = "Life Drain"] Zone2 = 45420,
      #[doc = "Levers"] Zone3 = 11692,
      #[doc = "Bridge Wolves"] Zone4 = 54552,
      #[doc = "More Wolves"] Zone5 = 1760,
      #[doc = "Energy Drain"] Zone6 = 40330,
      #[doc = "Exhaustion"] Zone7 = 60114,
      #[doc = "Pillars"] Zone8 = 37191,
      #[doc = "Blood Drinkers"] Zone9 = 35500,
      #[doc = "Bridge"] Zone10 = 34278,
      #[doc = "Urgoz 1"] Zone11 = 15529,
    },
    Deep = {
      #[doc = "Room 1 completion opens Room 5."] Room1_first = 12669,
      #[doc = "Room 1 completion opens Room 5."] Room1_second = 11692,
      #[doc = "Room 2 completion opens Room 5."] Room2_first = 54552,
      #[doc = "Room 2 completion opens Room 5."] Room2_second = 1760,
      #[doc = "Room 3 completion opens Room 5."] Room3_first = 45425,
      #[doc = "Room 3 completion opens Room 5."] Room3_second = 48290,
      #[doc = "Room 4 completion opens Room 5."] Room4_first = 40330,
      #[doc = "Room 4 completion opens Room 5."] Room4_second = 60114,
      #[doc = "Room 5 completion opens Rooms 1, 2, 3, 4, and 6."] Room5 = 29594,
      #[doc = "Room 6 completion opens Room 7."] Room6 = 49742,
      #[doc = "Room 7 completion opens Room 8."] Room7 = 55680,
      Room9 = 99887,
      #[doc = "Always open. Use to start Room 11 when it comes into range."] Room11 = 28961,
    },
    DoA = {
      Foundry_entrance_r1 = 39534,
      Foundry_r1_r2 = 6356,
      Foundry_r2_r3 = 45276,
      Foundry_r3_r4 = 55421,
      Foundry_r4_r5 = 49719,
      Foundry_r5_bb = 45667,
      Foundry_behind_bb = 1731,
      City_entrance = 63939,
      City_wall = 54727,
      City_jadoth = 64556,
      Veil_360_left = 13005,
      Veil_360_middle = 11772,
      Veil_360_right = 28851,
      Veil_derv = 56510,
      Veil_ranger = 4753,
      Veil_trench_necro = 46650,
      Veil_trench_mes = 29594,
      Veil_trench_ele = 49742,
      Veil_trench_monk = 55680,
      Veil_trench_gloom = 28961,
      Veil_to_gloom = 3,
      Gloom_to_foundry = 17955,
      #[doc = "Not really a door; has animation type 9 when closed."] Gloom_rift = 47069,
    },
  }
}

lua_func!(AgentPredicate, (agent: Agent) -> bool);
lua_func!(ItemPredicate, (item: Item) -> bool);
lua_func!(Predicate, () -> bool);

lua!(|gw_api: Arc<Gw>| {
  #[doc = "Guild Wars API."]
  gw = {
    agent = {
      change_target = async |agent_id: usize| -> Result<()> {
        gw_api.agent.change_target(agent_id);
        Ok(())
      },
      get_agent = async |agent_id: usize| -> Result<Option<Agent>> {
        if let Some(agent) = gw_api.agent.get_agent(agent_id) {
          Ok(Some(lua_models::agent::Agent::from_raw(agent, &gw_api)))
        } else {
          Ok(None)
        }
      },
      get_gadget = async |agent_id: usize| -> Result<Option<Gadget>> {
        if let Some(gadget) = gw_api.agent.get_gadget(agent_id) {
          Ok(Some(lua_models::agent::Gadget::from_raw(gadget, &gw_api)))
        } else {
          Ok(None)
        }
      },
      #[doc = "Get a list of all agent ids."]
      get_agent_ids = async || -> Result<Vec<u32>> {
        Ok(gw_api.agent.agents()
          .into_iter()
          .filter_map(|agent| {
            if agent.is_null() {
              None
            } else {
              let id = unsafe { (&raw const (*agent).agent_id).read_unaligned() };
              Some(id)
            }
          })
          .collect()
        )
      },
      get_player_agent_id = async || -> Result<usize> {
        Ok(gw_api.agent.get_player_agent_id())
      },
      get_player = async || -> Result<Option<Agent>> {
        if let Some(agent) = gw_api.agent.get_player() {
          Ok(Some(lua_models::agent::Agent::from_raw(agent, &gw_api)))
        } else {
          Ok(None)
        }
      },
      get_target_agent_id = async || -> Result<usize> {
        Ok(gw_api.agent.get_target_agent_id())
      },
      get_target_agent = async || -> Result<Option<Agent>> {
        if let Some(agent) = gw_api.agent.get_agent(gw_api.agent.get_target_agent_id()) {
          Ok(Some(lua_models::agent::Agent::from_raw(agent, &gw_api)))
        } else {
          Ok(None)
        }
      },
      #[doc = "Find an agent that matches the provided predicate function."]
      find = async |func: AgentPredicate| -> Result<Option<Agent>> {
        let result = gw_api.agent.agents()
          .into_iter()
          .filter_map(|base| models::agent::into_agent(base).ok())
          .map(|agent| lua_models::agent::Agent::from_raw(agent, &gw_api))
          .find(|agent| func.call(agent.clone()).unwrap_or(false));

        Ok(result)
      },
      #[doc = "Keep trying to find an agent that matches the provided predicate function until it is found. Returns the agent if found successfully, nil if it timed out. Defaults: timeout = 30seconds."]
      wait_until_found = async |func: AgentPredicate, timeout_secs: Option<u64>| -> Result<Option<Agent>> {
        let result = tokio::time::timeout(Duration::from_secs(timeout_secs.unwrap_or(30)), async {
          loop {
            tokio::time::sleep(Duration::from_millis(10)).await;

            for base_agent in gw_api.agent.agents().into_iter() {
              if let Ok(agent_ptr) = models::agent::into_agent(base_agent) {
                let agent = lua_models::agent::Agent::from_raw(agent_ptr, &gw_api);
                if func.call(agent).unwrap_or(false) {
                  let agent = lua_models::agent::Agent::from_raw(agent_ptr, &gw_api);
                  return agent;
                }
              }
            }
          }
        }).await;

        Ok(result.ok())
      },
      #[doc = "Get a list of agents that match the provided predicate function."]
      filter = async |func: AgentPredicate| -> Result<Vec<Agent>> {
        let agents = gw_api.agent.agents()
          .into_iter()
          .filter_map(|base| models::agent::into_agent(base).ok())
          .map(|agent| lua_models::agent::Agent::from_raw(agent, &gw_api))
          .filter(|agent| func.call(agent.clone()).unwrap_or(false))
          .collect::<Vec<_>>();

        Ok(agents)
      },
      #[doc = "Get the number of agents that match the provided predicate function."]
      count = async |func: AgentPredicate| -> Result<usize> {
        let mut count: usize = 0;
        for base_agent in gw_api.agent.agents().into_iter() {
          if let Ok(agent) = models::agent::into_agent(base_agent) {
            let agent = lua_models::agent::Agent::from_raw(agent, &gw_api);
            if func.call(agent).unwrap_or(false) {
              count += 1;
            }
          }
        }

        Ok(count)
      },
    },
    interact = {
      change_target = async |agent_id: usize| -> Result<()> {
        gw_api.agent.change_target(agent_id);
        Ok(())
      },
      drop_gold = async |amount: u32| -> Result<()> {
        let total_gold = gw_api.item.get_gold_on_character();
        if amount <= total_gold && gw_api.map.get_instance_type() == models::map::InstanceType::Explorable {
          gw_api.interact.drop_gold(amount);
        }
        Ok(())
      },
      interact_with_npc = async |agent_id: u32| -> Result<()> {
        gw_api.interact.interact_with_npc(agent_id as usize);
        Ok(())
      },
      #[doc = "Open the currently targeted chest using a key or lockpick."]
      open_chest = async |use_key: bool| -> Result<()> {
        gw_api.interact.open_chest(use_key);
        Ok(())
      },
      open_xunlai_chest = async || -> Result<()> {
        gw_api.interact.open_xunlai_chest();
        Ok(())
      },
      send_dialog = async |dialog_id: u32| -> Result<()> {
        gw_api.interact.send_dialog(dialog_id);
        Ok(())
      },
      send_first_dialog = async || -> Result<()> {
        gw_api.interact.send_first_dialog();
        Ok(())
      },
      send_chat = async |channel: models::chat::ChatTextChannel, message: String| -> Result<()> {
        gw_api.chat.send_chat(channel, &message);
        Ok(())
      },
      #[doc = "Send a raw packet to the server."]
      send_packet = async |packet: mlua::Variadic<usize>| -> Result<()> {
        gw_api.packet.send_sized_packet(packet.to_vec());
        Ok(())
      },
    },
    map = {
      is_door_open = async |door_id: u32| -> Result<bool> {
        Ok(gw_api.map.is_door_open(door_id))
      },
      is_doa_city_completed = async || -> Result<bool> {
        Ok(gw_api.map.is_doa_city_completed())
      },
      is_doa_foundry_completed = async || -> Result<bool> {
        Ok(gw_api.map.is_doa_foundry_completed())
      },
      is_doa_gloom_completed = async || -> Result<bool> {
        Ok(gw_api.map.is_doa_gloom_completed())
      },
      is_doa_veil_completed = async || -> Result<bool> {
        Ok(gw_api.map.is_doa_veil_completed())
      },
      get_instance_type = async || -> Result<models::map::InstanceType> {
        Ok(gw_api.map.get_instance_type())
      },
      get_map_id = async || -> Result<Option<models::map::MapId>> {
        Ok(gw_api.map.get_map_id())
      },
      travel = async |map_id: models::map::MapId| -> Result<()> {
        gw_api.map.travel(map_id);
        Ok(())
      },
    },
    player = {
      get_agent = async || -> Result<Option<Agent>> {
        if let Some(agent) = gw_api.agent.get_player() {
          Ok(Some(lua_models::agent::Agent::from_raw(agent, &gw_api)))
        } else {
          Ok(None)
        }
      },
      #[doc = "Returns true if the player has this skill on the skillbar."]
      has_skill = async |skill_id: models::skill::SkillId| -> Result<bool> {
        Ok(gw_api.player.has_skill(skill_id))
      },
      use_skill = async |skill_id: models::skill::SkillId| -> Result<()> {
        gw_api.player.use_skill(skill_id);
        Ok(())
      },
      #[doc = "Returns true if the player is currently affected by this effect."]
      has_effect = async |skill_id: models::skill::SkillId| -> Result<bool> {
        Ok(gw_api.player.has_effect(skill_id))
      },
      #[doc = "Get how long before this skill is ready to use in milliseconds."]
      get_skill_cooldown = async |skill_id: models::skill::SkillId| -> Result<Option<u32>> {
        Ok(gw_api.player.get_skill_cooldown(skill_id))
      },
      #[doc = "Get how long before this effect ends in milliseconds."]
      get_effect_remaining_duration = async |skill_id: models::skill::SkillId| -> Result<u32> {
        match gw_api.player.get_effect_remaining_duration_by_skill_id(skill_id) {
          Some(EffectDuration::Finite { remaining, .. }) => Ok(remaining),
          Some(EffectDuration::Infinite) => Ok(u32::MAX),
          None => Ok(0),
        }
      },
      #[doc = "Equip an item by its unique id, which can be found in the Info window."]
      equip_item = async |unique_id: String| -> Result<()> {
        let (model_id, modifiers) = utils::decode_unique_item_id(&unique_id)
          .map_err(|_| mlua::Error::RuntimeError(format!("Invalid unique item id: {}", unique_id)))?;
        if let Some(item) = gw_api.item.find_item(model_id, modifiers) && let Some(item_id) = read_ptr!(item, .item_id) {
          gw_api.item.equip_item(item_id);
        } else {
          gw_api.chat.print_chat(models::chat::ChatChannel::Warning, "Could not equip item, the item was not found.");
        }

        Ok(())
      },
      use_item = async |model_id: u32| -> Result<()> {
        let _ = gw_api.item.use_item_by_model_id(model_id);
        Ok(())
      },
      remove_title = async || -> Result<()> {
        gw_api.player.remove_active_title();
        Ok(())
      },
      #[doc = "Remove and re-apply the current title."]
      reapply_title = async || -> Result<()> {
        if let Some(title) = gw_api.player.get_active_title() {
          gw_api.player.remove_active_title();
          gw_api.player.set_active_title(title);
        }
        Ok(())
      },
      set_title = async |title_id: models::player::TitleId| -> Result<()> {
        gw_api.player.set_active_title(title_id);
        Ok(())
      },
      #[doc = "Start moving to the specified coordinates."]
      start_moving = async |x: f32, y: f32| -> Result<()> {
        gw_api.player.move_to(x, y);
        Ok(())
      },
      #[doc = "Move to the specified coordinates and wait until the player is within range. Returns true if the player arrived successfully, false if it timed out. Defaults: range = 100, timeout = 30seconds."]
      move_to = async |x: f32, y: f32, range: Option<f32>, timeout_secs: Option<u64>| -> Result<bool> {
        let result = tokio::time::timeout(Duration::from_secs(timeout_secs.unwrap_or(30)), async {
          gw_api.player.move_to(x, y);
          let range = range.unwrap_or(100.);
          let range_sq = range * range;

          loop {
            tokio::time::sleep(Duration::from_millis(10)).await;
            if let Some(player) = gw_api.agent.get_player() {
              let player_x = unsafe { (&raw const (*player).base.x).read_unaligned() };
              let player_y = unsafe { (&raw const (*player).base.y).read_unaligned() };

              let dist_sq = (player_x - x)*(player_x - x) + (player_y - y)*(player_y - y);
              if dist_sq <= range_sq {
                return true;
              }
            }
          }
        }).await;

        Ok(result.unwrap_or(false))
      },
      #[doc = "Gets the player's distance from the specified coordinates."]
      distance_from = async |x: f32, y: f32| -> Result<f32> {
        if let Some(player) = gw_api.agent.get_player() {
          let player_x = unsafe { (&raw const (*player).base.x).read_unaligned() };
          let player_y = unsafe { (&raw const (*player).base.y).read_unaligned() };

          let dist_sq = (player_x - x)*(player_x - x) + (player_y - y)*(player_y - y);
          return Ok(dist_sq.sqrt());
        }

        Ok(0f32)
      },
      get_primary_profession = async || -> Result<Option<models::player::ProfessionId>> {
        if let Some(player) = gw_api.agent.get_player() {
          let profession = unsafe { (&raw const (*player).primary_profession).read_unaligned() };
          Ok(Some(profession))
        } else {
          Ok(None)
        }
      },
      get_secondary_profession = async || -> Result<Option<models::player::ProfessionId>> {
        if let Some(player) = gw_api.agent.get_player() {
          let profession = unsafe { (&raw const (*player).secondary_profession).read_unaligned() };
          Ok(Some(profession))
        } else {
          Ok(None)
        }
      },
      get_party_size = async || -> Result<u32> {
        Ok(gw_api.player.get_party_size())
      },
    },
    quest = {
      is_completed = async |quest_name: String| -> Result<bool> {
        Ok(gw_api.quest.is_completed(&quest_name))
      },
      is_started = async |quest_name: String| -> Result<bool> {
        Ok(gw_api.quest.is_started(&quest_name))
      },
      has_objective = async |quest_name: String, objective: String| -> Result<bool> {
        Ok(gw_api.quest.has_objective(&quest_name, &objective))
      },
      has_completed_objective = async |quest_name: String, objective: String| -> Result<bool> {
        Ok(gw_api.quest.has_completed_objective(&quest_name, &objective))
      },
    },
    util = {
      log = async |message: String| -> Result<()> {
        gw_api.chat.print_chat(models::chat::ChatChannel::Advisory, &message);
        Ok(())
      },
      #[doc = "Wait for the specified number of milliseconds."]
      wait = async |duration_ms: u32| -> Result<()> {
        tokio::time::sleep(Duration::from_millis(duration_ms.into())).await;
        Ok(())
      },
      #[doc = "Wait until the provided predicate function returns true."]
      wait_until = async |func: Predicate| -> Result<()> {
        while !func.call(())? {
          tokio::time::sleep(Duration::from_millis(10)).await;
        }
        Ok(())
      },
    },
  }
});
