use std::{
  collections::HashMap,
  sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
  },
  time::{Duration, Instant},
};

use anyhow::Result;
use hudhook::imgui::{self, TextureId, TreeNodeFlags};

use crate::{
  fb::{ApiMessage, consumables::ConsumablesApiMessage, models::ConsumableId},
  gw::{
    Gw, constants,
    models::{
      map::InstanceType,
      packet::{Packet, PostProcessPacket},
      player::TitleId,
      skill::SkillId,
    },
  },
  read_ptr,
  ui::{Module, common::render, config::Config},
};

pub mod config;
pub mod textures;

const DELAY: Duration = Duration::from_millis(5000);
const OVERLAP: Duration = Duration::from_millis(1000);
const OVERLAP_LONG: Duration = Duration::from_millis(1500);

const DISPLAY_LIST: &[ConsumableId] = &[
  ConsumableId::EssenceOfCelerity,
  ConsumableId::GrailOfMight,
  ConsumableId::ArmorOfSalvation,
  ConsumableId::RedRockCandy,
  ConsumableId::BlueRockCandy,
  ConsumableId::GreenRockCandy,
  ConsumableId::BirthdayCupcake,
  ConsumableId::CandyApple,
  ConsumableId::SliceOfPumpkinPie,
  ConsumableId::GoldenEgg,
  ConsumableId::CandyCorn,
  ConsumableId::LunarFortune,
  ConsumableId::DrakeKabob,
  ConsumableId::BowlOfSkalefinSoup,
  ConsumableId::PahnaiSalad,
  ConsumableId::WarSupply,
  ConsumableId::Alcohol,
  ConsumableId::MoraleBoost5,
  ConsumableId::MoraleBoost10,
  ConsumableId::OutpostSpeedBoost,
];

const MULTI_EFFECT_CONSUMABLES: &[(u32, &[ConsumableId])] = &[
  (
    constants::item::consumables::HeroesTrifecta,
    &[
      ConsumableId::ArmorOfSalvation,
      ConsumableId::EssenceOfCelerity,
      ConsumableId::GrailOfMight,
    ],
  ),
  (
    constants::item::consumables::EmpoweringFeast,
    &[
      ConsumableId::BirthdayCupcake,
      ConsumableId::CandyApple,
      ConsumableId::CandyCorn,
      ConsumableId::GoldenEgg,
      ConsumableId::SliceOfPumpkinPie,
      ConsumableId::WarSupply,
    ],
  ),
];

const fn get_consumable_item_model_ids(consumable_id: &ConsumableId) -> &'static [u32] {
  match consumable_id {
    ConsumableId::Alcohol => &[
      constants::item::consumables::HuntersAle,
      constants::item::consumables::DwarvenAle,
      constants::item::consumables::WitchsBrew,
      constants::item::consumables::VialOfAbsinthe,
      constants::item::consumables::Eggnog,
      constants::item::consumables::BottleOfRiceWine,
      constants::item::consumables::ZehtukasJug,
      constants::item::consumables::BottleOfJuniberryGin,
      constants::item::consumables::BottleOfVabbianWine,
      constants::item::consumables::ShamrockAle,
      constants::item::consumables::HardAppleCider,
    ],
    ConsumableId::OutpostSpeedBoost => &[
      // 50% boost:
      constants::item::consumables::SugaryBlueDrink,
      // constants::item::consumables::DeliciousCake,
      constants::item::consumables::MinisTreatOfPurity,
      constants::item::consumables::ChocolateBunny,
      // 25% boost:
      constants::item::consumables::MandragorRootCake,
      constants::item::consumables::RedBeanCake,
      constants::item::consumables::Fruitcake,
      constants::item::consumables::CremeBrulee,
      constants::item::consumables::JarOfHoney,
      constants::item::consumables::KrytalLokum,
    ],
    ConsumableId::ArmorOfSalvation => &[constants::item::consumables::ArmorOfSalvation],
    ConsumableId::BirthdayCupcake => &[constants::item::consumables::BirthdayCupcake],
    ConsumableId::BlueRockCandy => &[constants::item::consumables::BlueRockCandy],
    ConsumableId::BowlOfSkalefinSoup => &[constants::item::consumables::BowlOfSkalefinSoup],
    ConsumableId::CandyApple => &[constants::item::consumables::CandyApple],
    ConsumableId::CandyCorn => &[constants::item::consumables::CandyCorn],
    ConsumableId::DrakeKabob => &[constants::item::consumables::DrakeKabob],
    ConsumableId::EssenceOfCelerity => &[constants::item::consumables::EssenceOfCelerity],
    ConsumableId::GoldenEgg => &[constants::item::consumables::GoldenEgg],
    ConsumableId::GrailOfMight => &[constants::item::consumables::GrailOfMight],
    ConsumableId::GreenRockCandy => &[constants::item::consumables::GreenRockCandy],
    ConsumableId::LunarFortune => &[
      constants::item::consumables::LunarFortunePig,
      constants::item::consumables::LunarFortuneRat,
      constants::item::consumables::LunarFortuneOx,
      constants::item::consumables::LunarFortuneTiger,
      constants::item::consumables::LunarFortuneRabbit,
      constants::item::consumables::LunarFortuneDragon,
      constants::item::consumables::LunarFortuneSnake,
      constants::item::consumables::LunarFortuneHorse,
      constants::item::consumables::LunarFortuneSheep,
      constants::item::consumables::LunarFortuneMonkey,
      constants::item::consumables::LunarFortuneRooster,
      constants::item::consumables::LunarFortuneDog,
    ],
    ConsumableId::PahnaiSalad => &[constants::item::consumables::PahnaiSalad],
    ConsumableId::RedRockCandy => &[constants::item::consumables::RedRockCandy],
    ConsumableId::SliceOfPumpkinPie => &[constants::item::consumables::SliceOfPumpkinPie],
    ConsumableId::WarSupply => &[constants::item::consumables::WarSupply],
    ConsumableId::MoraleBoost5 => &[constants::item::consumables::Honeycomb],
    ConsumableId::MoraleBoost10 => &[constants::item::consumables::PumpkinCookie],
  }
}

const fn get_consumable_effects(consumable_id: ConsumableId) -> &'static [SkillId] {
  match consumable_id {
    ConsumableId::OutpostSpeedBoost => &[
      SkillId::SugarJoltShort,
      SkillId::SugarJoltLong,
      SkillId::SugarRushShort,
      SkillId::SugarRushMedium,
      SkillId::SugarRushLong,
    ],
    ConsumableId::ArmorOfSalvation => &[SkillId::ArmorOfSalvationItemEffect],
    ConsumableId::EssenceOfCelerity => &[SkillId::EssenceOfCelerityItemEffect],
    ConsumableId::GrailOfMight => &[SkillId::GrailOfMightItemEffect],
    ConsumableId::BirthdayCupcake => &[SkillId::BirthdayCupcakeSkill],
    ConsumableId::BlueRockCandy => &[SkillId::BlueRockCandyRush],
    ConsumableId::BowlOfSkalefinSoup => &[SkillId::SkaleVigor],
    ConsumableId::CandyApple => &[SkillId::CandyAppleSkill],
    ConsumableId::CandyCorn => &[SkillId::CandyCornSkill],
    ConsumableId::DrakeKabob => &[SkillId::DrakeSkin],
    ConsumableId::GoldenEgg => &[SkillId::GoldenEggSkill],
    ConsumableId::GreenRockCandy => &[SkillId::GreenRockCandyRush],
    ConsumableId::LunarFortune => &[SkillId::LunarBlessing],
    ConsumableId::PahnaiSalad => &[SkillId::PahnaiSaladItemEffect],
    ConsumableId::RedRockCandy => &[SkillId::RedRockCandyRush],
    ConsumableId::SliceOfPumpkinPie => &[SkillId::PieInducedEcstasy],
    ConsumableId::WarSupply => &[SkillId::WellSupplied],
    _ => &[],
  }
}

const fn is_outpost_consumable(consumable_id: ConsumableId) -> bool {
  matches!(consumable_id, ConsumableId::OutpostSpeedBoost)
}

pub struct Consumables {
  gw: Arc<Gw>,
  alcohol_level: Arc<AtomicU32>,
  last_used: HashMap<ConsumableId, Instant>,
  _cleanup: Option<Box<dyn FnOnce() + Send + Sync>>,
}

impl Drop for Consumables {
  fn drop(&mut self) {
    log::debug!("Dropping Consumables");

    if let Some(cleanup) = self._cleanup.take() {
      cleanup();
    }
  }
}

impl Consumables {
  fn upkeep_explorable_consumables(&mut self, config: &Config) {
    let now = Instant::now();

    for (item_model_id, consumable_ids) in MULTI_EFFECT_CONSUMABLES {
      if consumable_ids.iter().all(|consumable_id| {
        config.consumables.selected.contains(consumable_id) && self.should_use(*consumable_id, OVERLAP_LONG)
      }) {
        let was_used = self.gw.item.use_item_by_model_id(*item_model_id);
        if was_used {
          for consumable_id in consumable_ids.iter() {
            self.last_used.insert(*consumable_id, now);
          }
        }
      }
    }

    for consumable_id in config.consumables.selected.iter() {
      if is_outpost_consumable(*consumable_id) || !self.should_use(*consumable_id, OVERLAP) {
        continue;
      }

      match consumable_id {
        ConsumableId::MoraleBoost5 | ConsumableId::MoraleBoost10 => {
          let morale = read_ptr!(self.gw.thread.get_game_context(), .world.morale).unwrap_or(100);
          if morale < 100 {
            let dp_removal = &[
              constants::item::consumables::PeppermintCandyCane,
              constants::item::consumables::RefinedJelly,
              constants::item::consumables::ShiningBladeRations,
              constants::item::consumables::WintergreenCandyCane,
            ];
            if self.gw.item.use_first_item_by_model_id(dp_removal) {
              self.last_used.insert(*consumable_id, now);
              continue;
            }
          }

          match consumable_id {
            ConsumableId::MoraleBoost10 if morale < 110 => {
              let item_model_id = constants::item::consumables::PumpkinCookie;
              if self.gw.item.use_item_by_model_id(item_model_id) {
                self.last_used.insert(*consumable_id, now);
              }
            }
            ConsumableId::MoraleBoost5 if morale < 105 => {
              let item_model_id = constants::item::consumables::Honeycomb;
              if self.gw.item.use_item_by_model_id(item_model_id) {
                self.last_used.insert(*consumable_id, now);
              }
            }
            _ => {}
          }
        }
        _ => {
          let item_model_ids = get_consumable_item_model_ids(consumable_id);
          if self.gw.item.use_first_item_by_model_id(item_model_ids) {
            self.last_used.insert(*consumable_id, now);
          }
        }
      }
    }
  }

  fn upkeep_outpost_consumables(&mut self, config: &Config) {
    for consumable_id in config.consumables.selected.iter() {
      if !is_outpost_consumable(*consumable_id) || !self.should_use(*consumable_id, OVERLAP) {
        continue;
      }

      let item_model_ids = get_consumable_item_model_ids(consumable_id);
      if self.gw.item.use_first_item_by_model_id(item_model_ids) {
        self.last_used.insert(*consumable_id, Instant::now());
      }
    }
  }

  /// Returns true if this consumable is about to run out and has not been popped recently.
  /// The `overlap` argument determines how close to timing out the consumable should be re-popped,
  /// which is useful to ensure that multi-effect consumables are used in preference to single-effect ones.
  fn should_use(&self, consumable_id: ConsumableId, overlap: Duration) -> bool {
    if self
      .last_used
      .get(&consumable_id)
      .is_some_and(|last_used| last_used.elapsed() <= DELAY)
    {
      return false;
    }

    match consumable_id {
      ConsumableId::Alcohol => self.alcohol_level.load(Ordering::Relaxed) <= 1,
      ConsumableId::MoraleBoost5 | ConsumableId::MoraleBoost10 => {
        let morale = read_ptr!(self.gw.thread.get_game_context(), .world.morale).unwrap_or(100);
        let desired_morale: u32 = if consumable_id == ConsumableId::MoraleBoost10 {
          110
        } else {
          105
        };

        morale < desired_morale
      }
      _ => {
        let overlap_ms = overlap.as_millis();
        !get_consumable_effects(consumable_id)
          .iter()
          .any(|skill_id| self.gw.player.get_effect_remaining_duration_by_skill_id(*skill_id) as u128 > overlap_ms)
      }
    }
  }
}

impl Module for Consumables {
  fn render(&mut self, ui: &hudhook::imgui::Ui, textures: &HashMap<&str, TextureId>, config: &mut Config) -> bool {
    if !config.consumables.enabled {
      return false;
    }

    let mut config_changed = false;

    ui.window("Consumables")
      .collapsed(config.consumables.collapsed, imgui::Condition::FirstUseEver)
      .position(config.consumables.position, imgui::Condition::FirstUseEver)
      .size(config.consumables.size, imgui::Condition::FirstUseEver)
      .movable(!config.lock_windows)
      .resizable(!config.lock_windows)
      .build(|| {
        let pos = ui.window_pos();
        if pos != config.consumables.position {
          config.consumables.position = pos;

          if !ui.is_mouse_down(imgui::MouseButton::Left) {
            config_changed = true;
          }
        }

        let size = ui.window_size();
        if size != config.consumables.size {
          config.consumables.size = size;

          if !ui.is_mouse_down(imgui::MouseButton::Left) {
            config_changed = true;
          }
        }

        let draw_list = ui.get_window_draw_list();

        let icon_size = config.consumables.icon_size;
        let border = 2.;
        let armed_color = [0., 0.5, 0.];
        let available_width = ui.content_region_avail()[0];
        let spacing_x = ui.clone_style().item_spacing[0];
        let columns = ((available_width + spacing_x) / (icon_size + spacing_x))
          .max(1.)
          .floor() as usize;

        if ui.button_with_size(
          if config.consumables.armed { "Armed" } else { "Disarmed" },
          [available_width, 0.],
        ) {
          config.consumables.armed = !config.consumables.armed;
          config_changed = true;
        }
        if config.consumables.armed {
          draw_list
            .add_rect(ui.item_rect_min(), ui.item_rect_max(), armed_color)
            .thickness(border)
            .build();
        }

        for (i, consumable_id) in DISPLAY_LIST.iter().enumerate() {
          let enabled = config.consumables.selected.contains(consumable_id);

          let item_model_ids = get_consumable_item_model_ids(consumable_id);
          let quantity = self.gw.item.count_item_quantity_by_model_ids(item_model_ids);

          if i % columns != 0 {
            ui.same_line();
          }

          let asset_id = textures::get_texture_asset_id(consumable_id);
          let texture_id = textures.get(asset_id);

          if let Some(texture_id) = texture_id {
            if ui.invisible_button(format!("##{asset_id}"), [icon_size, icon_size]) {
              if enabled {
                config.consumables.selected.remove(consumable_id);
              } else {
                config.consumables.selected.insert(*consumable_id);
              }
              config_changed = true;
            }

            let tl = ui.item_rect_min();
            let br = ui.item_rect_max();
            if enabled {
              draw_list.add_rect(tl, br, armed_color).filled(true).build();
            }
            draw_list.add_image(*texture_id, tl, br).build();
            draw_list.add_text(tl, [1., 1., 1.], format!("{quantity}"));
          } else {
            ui.text("X");
          }
        }
      });

    config_changed
  }

  fn render_settings(
    &mut self,
    ui: &hudhook::imgui::Ui,
    _textures: &HashMap<&str, TextureId>,
    config: &mut Config,
  ) -> bool {
    let mut config_changed = false;

    let start_pos = ui.cursor_pos();

    let checkbox_width = render::get_checkbox_width(ui);
    let x_offset = ui.content_region_avail()[0] - checkbox_width;

    if x_offset > 0. {
      ui.set_cursor_pos([start_pos[0] + x_offset, start_pos[1]]);
    }

    if ui.checkbox("##enabled", &mut config.consumables.enabled) {
      config_changed = true;
    }
    if ui.is_item_hovered() {
      ui.tooltip_text(if config.consumables.enabled {
        "Disable consumables"
      } else {
        "Enable consumables"
      });
    }

    ui.set_cursor_pos(start_pos);

    let tree = {
      let _token = ui.push_style_color(imgui::StyleColor::FrameBg, [1., 0., 0., 1.]);
      ui.tree_node_config("Consumables")
        .flags(TreeNodeFlags::FRAMED | TreeNodeFlags::OPEN_ON_ARROW | TreeNodeFlags::OPEN_ON_DOUBLE_CLICK)
        .push()
    };

    if let Some(_token) = tree {
      ui.indent();

      let mut icon_size = config.consumables.icon_size as i32;
      if ui.slider("Icon Size", 6, 128, &mut icon_size) {
        config.consumables.icon_size = icon_size as f32;
        config_changed = true;
      }

      ui.unindent();
    }

    config_changed
  }

  fn process_api_messages(&mut self, config: &mut Config, messages: &[ApiMessage]) -> bool {
    let mut config_changed = false;

    for message in messages {
      if let ApiMessage::Consumables(message) = message {
        match message {
          ConsumablesApiMessage::Arm => {
            config.consumables.armed = true;
            config_changed = true;
          }
          ConsumablesApiMessage::Disarm => {
            config.consumables.armed = false;
            config_changed = true;
          }
          ConsumablesApiMessage::EnableById(id) => {
            if config.consumables.selected.insert(*id) {
              config_changed = true;
            }
          }
          ConsumablesApiMessage::DisableById(id) => {
            if config.consumables.selected.remove(id) {
              config_changed = true;
            }
          }
        }
      }
    }

    if config.consumables.armed {
      match self.gw.map.get_instance_type() {
        InstanceType::Explorable => self.upkeep_explorable_consumables(config),
        InstanceType::Outpost => self.upkeep_outpost_consumables(config),
        _ => {}
      }
    }

    config_changed
  }
}

pub fn init(gw: Arc<Gw>) -> Result<Consumables> {
  let drunkard_points = AtomicU32::new(gw.player.get_title_points(TitleId::Drunkard).unwrap_or(0));
  let alcohol_level = Arc::new(AtomicU32::new(0));
  let alcohol_level_ref = alcohol_level.clone();
  let tint_6_level = AtomicU32::new(0);

  let gw_ref = gw.clone();
  let id = gw
    .packet
    .register_packet_received_hook::<PostProcessPacket>(PostProcessPacket::HEADER, move |packet| {
      let packet = unsafe { packet.read_unaligned() };
      if packet.tint == 8 && packet.level == 5 {
        // Pahnai salad
        return false;
      }

      let drunkard_points_gained =
        gw_ref.player.get_title_points(TitleId::Drunkard).unwrap_or(0) - drunkard_points.load(Ordering::Relaxed);

      if packet.tint == 6 {
        // Tint 6, level 5 - the trouble zone for lunars!
        // Also used for krytan brandy (level 5 alcohol)
        let previous_tint_6_level = tint_6_level.swap(packet.level, Ordering::Relaxed);

        if packet.level == 5
          && (previous_tint_6_level < packet.level - 1 || (previous_tint_6_level == 5 && drunkard_points_gained < 1))
        {
          // If we've jumped a level, or the last packet was also level 5 and no points were gained, then its not alcohol.
          // NOTE: All alcohol progresses from 1 to 5, but lunars just dive in at level 5.
          return false;
        }
      }

      alcohol_level_ref.store(packet.level, Ordering::Relaxed);

      false
    });

  let gw_ref = gw.clone();
  Ok(Consumables {
    gw,
    alcohol_level,
    last_used: HashMap::new(),
    _cleanup: Some(Box::new(move || {
      gw_ref
        .packet
        .deregister_packet_received_hook(PostProcessPacket::HEADER, &id);
    })),
  })
}
