use std::{
  collections::HashMap,
  sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
  },
};

use anyhow::Result;
use hudhook::imgui::{StyleColor, TextureId, TreeNodeFlags};

use crate::{
  gw::{
    Gw,
    models::{
      player::ProfessionId,
      skill::{SkillId, SkillType},
      ui::FrameState,
    },
  },
  read_ptr,
  ui::{FontType, Module, common::render},
  utils::Cleanup,
};

pub mod config;

#[derive(Default)]
struct SkillFrameInfo {
  top: f32,
  left: f32,
  width: f32,
  height: f32,
}

enum SkillFrameLayout {
  SingleRow,
  SingleColumn,
  DoubleRow,
  DoubleColumn,
}

pub struct Overlay {
  _cleanup: Cleanup,

  gw: Arc<Gw>,
  skill_frames: [Option<SkillFrameInfo>; 8],
  skill_frames_dirty: Arc<AtomicBool>,
  skill_frames_layout: SkillFrameLayout,
}

impl Module for Overlay {
  fn render(
    &mut self,
    ui: &hudhook::imgui::Ui,
    _textures: &HashMap<&'static str, TextureId>,
    config: &mut super::config::Config,
  ) -> bool {
    if !config.overlays.enabled {
      return false;
    }

    if config.overlays.effects.enabled
      && let Some(effects) = self.gw.player.get_effects()
    {
      let frame = self.gw.ui.frame.get_frame_by_label("Effects");
      if !frame.is_null() {
        for effect in effects.iter() {
          let Some((remaining, duration)) = self.gw.player.get_effect_remaining_duration(effect) else {
            continue;
          };
          if duration == 0 {
            continue;
          }

          let skill_id = unsafe { (&raw const (*effect).skill_id).read_unaligned() };
          let effect_frame = self.gw.ui.frame.get_child_frame(frame, skill_id as usize + 0x4);
          if effect_frame.is_null() {
            continue;
          }
          let position = unsafe { (&raw const (*effect_frame).position) };
          let (left, top) = self.gw.ui.frame.get_frame_top_left_on_screen(position);
          let (width, height) = self.gw.ui.frame.get_size_on_screen(position);
          let skill_frame_info = SkillFrameInfo {
            top,
            left,
            width,
            height,
          };

          Self::draw_effect_duration(ui, &config.overlays.effects, &skill_frame_info, remaining);
        }
      }
    }

    if let Some(skillbar) = self.gw.player.get_skill_bar() {
      let cooldown_config = &mut config.overlays.skillbar.cooldown;
      let effects_config = &mut config.overlays.skillbar.effects;
      if cooldown_config.enabled || effects_config.enabled {
        if self.skill_frames_dirty.load(Ordering::Relaxed) {
          self.update_skillbar_position();
        }

        let skills = unsafe { (&raw const (*skillbar).skills).read_unaligned() };
        let has_shadow_form = skills.iter().any(|skill| { skill.skill_id } == SkillId::ShadowForm);
        for (i, skill) in skills.into_iter().enumerate() {
          let Some(skill_frame) = self.skill_frames[i].as_ref() else {
            continue;
          };

          if cooldown_config.enabled
            && let Some(cooldown) = self.gw.player.get_skill_cooldown(skill.skill_id)
            && cooldown > 0
          {
            Self::draw_skillbar_cooldown(ui, cooldown_config, skill_frame, cooldown);
          }

          if effects_config.enabled {
            let skill_data = self.gw.player.get_skill_data(skill.skill_id);
            let is_assassin_enchantment = read_ptr!(skill_data, .skill_type)
              .is_none_or(|skill_type| skill_type != SkillType::Enchantment)
              && read_ptr!(skill_data, .profession).is_none_or(|profession| profession != ProfessionId::Assassin);

            let gap = effects_config.gap;
            let offset = effects_config.offset;
            let size = effects_config.size;

            let durations = self.gw.player.get_effect_durations(skill.skill_id);
            match (i, &self.skill_frames_layout, effects_config.flipped) {
              (_, SkillFrameLayout::SingleRow, false) | (4.., SkillFrameLayout::DoubleRow, _) => {
                // overlay sits below the skillbar
                let left = skill_frame.left + 1.;
                let right = left + skill_frame.width - 1.;
                let mut top = skill_frame.top + skill_frame.height + offset;
                let mut bottom = top + size;
                if has_shadow_form && is_assassin_enchantment {
                  for (remaining, duration) in durations {
                    Self::draw_skillbar_effects(ui, effects_config, [left, top], [right, bottom], remaining, duration);
                    top += size + gap;
                    bottom += size + gap;
                  }
                } else {
                  if let Some((remaining, duration)) = durations.last() {
                    Self::draw_skillbar_effects(
                      ui,
                      effects_config,
                      [left, top],
                      [right, bottom],
                      *remaining,
                      *duration,
                    );
                  }
                }
              }
              (_, SkillFrameLayout::SingleRow, true) | (..4, SkillFrameLayout::DoubleRow, _) => {
                // overlay sits above the skillbar
                let left = skill_frame.left + 1.;
                let right = left + skill_frame.width - 1.;
                let mut bottom = skill_frame.top - offset;
                let mut top = bottom - size;
                if has_shadow_form && is_assassin_enchantment {
                  for (remaining, duration) in durations {
                    Self::draw_skillbar_effects(ui, effects_config, [left, top], [right, bottom], remaining, duration);
                    top -= size + gap;
                    bottom -= size + gap;
                  }
                } else {
                  if let Some((remaining, duration)) = durations.last() {
                    Self::draw_skillbar_effects(
                      ui,
                      effects_config,
                      [left, top],
                      [right, bottom],
                      *remaining,
                      *duration,
                    );
                  }
                }
              }
              (_, SkillFrameLayout::SingleColumn, false)
              | (1, SkillFrameLayout::DoubleColumn, _)
              | (3, SkillFrameLayout::DoubleColumn, _)
              | (5, SkillFrameLayout::DoubleColumn, _)
              | (7, SkillFrameLayout::DoubleColumn, _) => {
                // overlay sits right of the skillbar
                let mut left = skill_frame.left + skill_frame.width + offset;
                let mut right = left + size;
                let top = skill_frame.top + 1.;
                let bottom = top + skill_frame.height - 1.;
                if has_shadow_form && is_assassin_enchantment {
                  for (remaining, duration) in durations {
                    Self::draw_skillbar_effects(ui, effects_config, [left, top], [right, bottom], remaining, duration);
                    left += size + gap;
                    right += size + gap;
                  }
                } else {
                  if let Some((remaining, duration)) = durations.last() {
                    Self::draw_skillbar_effects(
                      ui,
                      effects_config,
                      [left, top],
                      [right, bottom],
                      *remaining,
                      *duration,
                    );
                  }
                }
              }
              (_, SkillFrameLayout::SingleColumn, true) | (_, SkillFrameLayout::DoubleColumn, _) => {
                // overlay sits left of the skillbar
                let mut right = skill_frame.left - offset;
                let mut left = right - size;
                let top = skill_frame.top + 1.;
                let bottom = top + skill_frame.height - 1.;
                if has_shadow_form && is_assassin_enchantment {
                  for (remaining, duration) in durations {
                    Self::draw_skillbar_effects(ui, effects_config, [left, top], [right, bottom], remaining, duration);
                    left -= size + gap;
                    right -= size + gap;
                  }
                } else {
                  if let Some((remaining, duration)) = durations.last() {
                    Self::draw_skillbar_effects(
                      ui,
                      effects_config,
                      [left, top],
                      [right, bottom],
                      *remaining,
                      *duration,
                    );
                  }
                }
              }
            }
          }
        }
      }
    }

    false
  }

  fn render_settings(
    &mut self,
    ui: &hudhook::imgui::Ui,
    _textures: &HashMap<&'static str, TextureId>,
    config: &mut super::config::Config,
  ) -> bool {
    let mut config_changed = false;

    config_changed |= render::settings(ui, "Overlays", &mut config.overlays.enabled, || {
      let tree = {
        let _token = ui.push_style_color(StyleColor::FrameBg, [1., 0., 0., 1.]);
        ui.tree_node_config("Skillbar")
          .flags(TreeNodeFlags::FRAMED | TreeNodeFlags::OPEN_ON_ARROW | TreeNodeFlags::OPEN_ON_DOUBLE_CLICK)
          .push()
      };

      if let Some(_token) = tree {
        ui.indent();

        if ui.checkbox(
          "Enable skill cooldown overlays",
          &mut config.overlays.skillbar.cooldown.enabled,
        ) {
          config_changed = true;
        }

        if ui.checkbox(
          "Enable skill effect overlays",
          &mut config.overlays.skillbar.effects.enabled,
        ) {
          config_changed = true;
        }

        if ui.checkbox("Flip skill effects", &mut config.overlays.skillbar.effects.flipped) {
          config_changed = true;
        }
        if ui.is_item_hovered() {
          ui.tooltip_text(
            "Only applies when the skillbar is a single row or column. When true, skill effects will appear above the skillbar if it is a row, or to the left if it is a column.",
          );
        }

        ui.unindent();
      }

      let tree = {
        let _token = ui.push_style_color(StyleColor::FrameBg, [1., 0., 0., 1.]);
        ui.tree_node_config("Effects")
          .flags(TreeNodeFlags::FRAMED | TreeNodeFlags::OPEN_ON_ARROW | TreeNodeFlags::OPEN_ON_DOUBLE_CLICK)
          .push()
      };

      if let Some(_token) = tree {
        ui.indent();

        if ui.checkbox("Enable effect overlays", &mut config.overlays.effects.enabled) {
          config_changed = true;
        }

        if ui.color_edit4("Background color", &mut config.overlays.effects.fill_color) {
          config_changed = true;
        }

        if ui.color_edit4("Text color", &mut config.overlays.effects.text_color) {
          config_changed = true;
        }

        ui.unindent();
      }
    });

    config_changed
  }

  fn process_api_messages(&mut self, _config: &mut super::config::Config, _messages: &[crate::fb::ApiMessage]) -> bool {
    false
  }
}

impl Overlay {
  fn draw_effect_duration(
    ui: &hudhook::imgui::Ui,
    config: &config::EffectsConfig,
    skill_frame: &SkillFrameInfo,
    remaining: u32,
  ) {
    let left = skill_frame.left;
    let right = left + skill_frame.width;
    let top = skill_frame.top;
    let bottom = top + skill_frame.height;

    let text = if remaining > 1000 {
      format!("{:.0}", remaining as f32 / 1000.)
    } else {
      format!("{:.1}", remaining as f32 / 1000.)
    };
    let [text_width, text_height] = ui.calc_text_size(&text);
    let x = right - text_width;
    let y = bottom - text_height;

    let draw_list = ui.get_background_draw_list();
    draw_list
      .add_rect([x, y], [right, bottom], config.fill_color)
      .filled(true)
      .build();
    draw_list.add_text([x, y], config.text_color, &text);
  }

  fn draw_skillbar_cooldown(
    ui: &hudhook::imgui::Ui,
    config: &config::SkillbarCooldownConfig,
    skill_frame: &SkillFrameInfo,
    cooldown: u32,
  ) {
    let left = skill_frame.left;
    let right = left + skill_frame.width;
    let top = skill_frame.top;
    let bottom = top + skill_frame.height;

    let font_type = match config.text_size_multiplier.clamp(1, 3) {
      3 => FontType::Default3X,
      2 => FontType::Default2X,
      _ => FontType::Default,
    };

    let font_id = ui.fonts().fonts()[font_type as usize];
    let _font_token = ui.push_font(font_id);

    let text = if cooldown > 1000 {
      format!("{:.0}", cooldown as f32 / 1000.)
    } else {
      format!("{:.1}", cooldown as f32 / 1000.)
    };
    let [text_width, text_height] = ui.calc_text_size(&text);
    let x = (right + left - text_width) / 2.;
    let y = (bottom + top - text_height) / 2.;

    let draw_list = ui.get_background_draw_list();
    draw_list
      .add_rect([x, y], [x + text_width, y + text_height], config.fill_color)
      .rounding(100.)
      .filled(true)
      .build();
    draw_list.add_text([x, y], config.text_color, &text);
  }

  fn draw_skillbar_effects(
    ui: &hudhook::imgui::Ui,
    config: &config::SkillbarEffectsConfig,
    [left, top]: [f32; 2],
    [right, bottom]: [f32; 2],
    remaining: u32,
    duration: u32,
  ) {
    let progress = if duration == 0 {
      1. // skill has infinite duration
    } else {
      remaining as f32 / duration as f32
    };
    let draw_list = ui.get_background_draw_list();

    let width = (right - left).abs();
    let height = (bottom - top).abs();
    if width > height {
      let fill_right = left + progress * width;
      draw_list
        .add_rect([left, top], [fill_right, bottom], config.fill_color)
        .filled(true)
        .build();
    } else {
      let fill_top = bottom - progress * height;
      draw_list
        .add_rect([left, fill_top], [right, bottom], config.fill_color)
        .filled(true)
        .build();
    }

    if duration > 0 && remaining < 100_000 {
      let text = if remaining > 1000 {
        format!("{:.0}", remaining as f32 / 1000.)
      } else {
        format!("{:.1}", remaining as f32 / 1000.)
      };
      let [text_width, text_height] = ui.calc_text_size(&text);
      let x = (right + left - text_width) / 2.;
      let y = (bottom + top - text_height) / 2.;
      draw_list.add_text([x, y], config.text_color, &text);
    }
  }

  fn update_skillbar_position(&mut self) {
    let frame = self.gw.ui.frame.get_frame_by_label("Skillbar");
    let frame = if frame.is_null() {
      self.gw.ui.frame.get_frame_by_label("MobileActionCluster")
    } else {
      frame
    };

    if frame.is_null() {
      return;
    }

    let frame_state = unsafe { (&raw const (*frame).state).read_unaligned() };
    if frame_state.contains(FrameState::IsHidden) || !frame_state.contains(FrameState::IsCreated) {
      return;
    }

    self.skill_frames = std::array::from_fn(|i| {
      let skill_frame = self.gw.ui.frame.get_child_frame(frame, i);
      if skill_frame.is_null() {
        return None;
      }

      let position = unsafe { (&raw const (*skill_frame).position) };
      let (left, top) = self.gw.ui.frame.get_frame_top_left_on_screen(position);
      let (width, height) = self.gw.ui.frame.get_size_on_screen(position);
      Some(SkillFrameInfo {
        top,
        left,
        width,
        height,
      })
    });
    if let (Some(first), Some(last)) = (self.skill_frames[0].as_ref(), self.skill_frames[7].as_ref()) {
      if first.top == last.top {
        self.skill_frames_layout = SkillFrameLayout::SingleRow;
      } else if first.left == last.left {
        self.skill_frames_layout = SkillFrameLayout::SingleColumn;
      } else if let Some(fourth) = self.skill_frames[3].as_ref() {
        self.skill_frames_layout = if first.top == fourth.top {
          SkillFrameLayout::DoubleRow
        } else {
          SkillFrameLayout::DoubleColumn
        };
      }
    }
    self.skill_frames_dirty.store(false, Ordering::Relaxed);
  }
}

pub fn init(gw: Arc<Gw>) -> Result<Overlay> {
  let skill_frames_dirty = Arc::new(AtomicBool::new(true));

  let skill_frames_dirty_ref = skill_frames_dirty.clone();
  let hook_id = gw.ui.register_send_ui_message_hooks::<()>(
    vec![
      gw.ui.frame.destroy_frame_ui_message_id,
      gw.ui.frame.frame_message_0x13_ui_message_id,
      gw.ui.frame.render_frame_message_0x33_ui_message_id,
      gw.ui.frame.set_layout_ui_message_id,
    ],
    move |_| {
      skill_frames_dirty_ref.store(true, Ordering::Relaxed);
    },
  );

  let gw_ref = gw.clone();
  Ok(Overlay {
    _cleanup: Cleanup::new(move || {
      gw_ref.ui.deregister_send_ui_message_hook(&hook_id);
    }),

    gw,
    skill_frames: [const { None }; 8],
    skill_frames_dirty,
    skill_frames_layout: SkillFrameLayout::SingleRow,
  })
}
