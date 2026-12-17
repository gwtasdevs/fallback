use std::sync::Arc;

use anyhow::Result;

use crate::{gw::Gw, ui::Module};

pub struct Overlay {
  gw: Arc<Gw>,
}

impl Module for Overlay {
  fn render(
    &mut self,
    ui: &hudhook::imgui::Ui,
    textures: &std::collections::HashMap<&'static str, hudhook::imgui::TextureId>,
    config: &mut super::config::Config,
  ) -> bool {
    todo!()
  }

  fn render_settings(
    &mut self,
    ui: &hudhook::imgui::Ui,
    textures: &std::collections::HashMap<&'static str, hudhook::imgui::TextureId>,
    config: &mut super::config::Config,
  ) -> bool {
    todo!()
  }

  fn process_api_messages(&mut self, config: &mut super::config::Config, messages: &[crate::fb::ApiMessage]) -> bool {
    todo!()
  }
}

impl Overlay {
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

    for i in 0..8 {
      let skill_frame = self.gw.ui.frame.get_child_frame(frame, i);
      if skill_frame.is_null() {
        return;
      }

      let position = unsafe { (&raw const (*skill_frame).position) };
      let (x, y) = self.gw.ui.frame.get_frame_top_left_on_screen(position);
      let (width, height) = self.gw.ui.frame.get_size_on_screen(position);
    }
  }
}

pub fn init(gw: Arc<Gw>) -> Result<Overlay> {
  Ok(Overlay { gw })
}
