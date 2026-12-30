use std::{
  collections::HashMap,
  f32::consts::FRAC_PI_2,
  sync::Arc,
  time::{Duration, Instant},
};

use anyhow::Result;
use arc_swap::ArcSwap;
use hudhook::imgui::{self, TextureId};
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{Debouncer, new_debouncer};
use tokio_util::sync::{CancellationToken, DropGuard};

use crate::{
  fb::{ApiMessage, compass::CompassApiMessage},
  gw::{
    Gw,
    models::{map::InstanceType, ui_message::AgentNameTagUiMessage},
  },
  ui::{
    Module,
    common::{color_to_argb_number, render},
    config::Config,
  },
  utils::{CONFIG_PATH, Cleanup},
};
use models::{marker::Marker, marker_group::MarkerGroup, shape::Shape};
use watchers::files::watch_files;

pub mod config;
pub mod models;
mod watchers;

enum CompassShift {
  None,
  Shifting { start_pos: [f32; 2] },
  Shifted { timestamp: Instant, x: f32, y: f32 },
}

pub struct Compass {
  // drop order is important here
  _cleanup: Cleanup,
  _debouncer: Option<Debouncer<RecommendedWatcher>>,
  markers_root: Arc<ArcSwap<MarkerGroup>>,
  shift: CompassShift,
  gw: Arc<Gw>,
  _cancel_guard: DropGuard,
}

impl Module for Compass {
  fn render(&mut self, ui: &imgui::Ui, _textures: &HashMap<&str, TextureId>, config: &mut Config) -> bool {
    if !config.compass.enabled || self.gw.map.get_instance_type() == InstanceType::Loading {
      return false;
    }

    let mut config_changed = false;

    if !config.lock_windows {
      let mut size = [config.compass.size, config.compass.size];
      if render::resize_window(
        ui,
        "##compass",
        [100., 100.],
        Some(1.),
        &mut config.compass.position,
        &mut size,
      ) {
        config.compass.size = size[0];
        config_changed = true;
      }
    }

    if let Some(player) = self.gw.agent.get_player() {
      let draw_list = ui.get_background_draw_list();
      let io = ui.io();
      let [mouse_x, mouse_y] = io.mouse_pos;
      let [shift_x, shift_y] = match self.shift {
        CompassShift::None => [0., 0.],
        CompassShift::Shifting { start_pos } => [mouse_x - start_pos[0], mouse_y - start_pos[1]],
        CompassShift::Shifted { x, y, .. } => [x, y],
      };
      let radius = config.compass.size * 0.5;
      let [center_x, center_y] = [config.compass.position[0] + radius, config.compass.position[1] + radius];
      // let [center_x, center_y] = config.compass.position;
      let scale = radius / 5000.;
      let player_x = unsafe { (&raw const (*player).base.x).read_unaligned() };
      let player_y = unsafe { (&raw const (*player).base.y).read_unaligned() };
      let camera_rotation = FRAC_PI_2 - self.gw.camera.get_yaw();
      let rotation_cos = camera_rotation.cos();
      let rotation_sin = camera_rotation.sin();

      let transform = move |x: f32, y: f32| {
        // transforms a game coordinate into an imgui screen coordinate

        // translate so that the player position is the origin
        let x = x - player_x;
        let y = y - player_y;

        // rotate based on the camera
        let (x, y) = (x * rotation_cos - y * rotation_sin, x * rotation_sin + y * rotation_cos);

        // flip y-axis because in imgui, 0 is at the top of the screen
        let y = -y;

        // scale & translate by the user settings
        let (x, y) = (center_x + x * scale, center_y + y * scale);

        // translate by the amount shifted (by shift-click & drag)
        let x = x + shift_x;
        let y = y + shift_y;

        [x, y]
      };
      let un_transform = move |x: f32, y: f32| {
        // transforms an imgui screen coordinate into a game coordinate

        // un-translate by the amount shifted (by shift-click & drag)
        let x = x - shift_x;
        let y = y - shift_y;

        // un-translate and un-scale the user settings
        let (x, y) = ((x - center_x) / scale, (y - center_y) / scale);

        // un-flip y-axis because in imgui, 0 is at the top of the screen
        let y = -y;

        // un-rotate the camera rotation
        let (x, y) = (x * rotation_cos + y * rotation_sin, y * rotation_cos - x * rotation_sin);

        // un-translate from the player position at the origin
        let x = x + player_x;
        let y = y + player_y;

        [x, y]
      };

      let agents = self.gw.agent.agents();
      let pathing_maps = self.gw.map.get_pathing_maps();

      let min_bounds = [center_x - radius, center_y - radius];
      let max_bounds = [center_x + radius, center_y + radius];

      draw_list.with_clip_rect(min_bounds, max_bounds, || {
        // pathing maps
        if let Some(pathing_maps) = pathing_maps {
          for map in pathing_maps.iter() {
            if map.is_null() {
              continue;
            }

            let trapezoid_count = unsafe { (&raw const (*map).trapezoid_count).read_unaligned() } as usize;
            for i in 0..trapezoid_count {
              let trapezoids = unsafe { (&raw const (*map).trapezoids).read_unaligned() };
              if trapezoids.is_null() {
                continue;
              }
              let trapezoid = unsafe { trapezoids.add(i) };
              if trapezoid.is_null() {
                continue;
              }

              let xtl = unsafe { (&raw const (*trapezoid).xtl).read_unaligned() };
              let xbl = unsafe { (&raw const (*trapezoid).xbl).read_unaligned() };
              let xtr = unsafe { (&raw const (*trapezoid).xtr).read_unaligned() };
              let xbr = unsafe { (&raw const (*trapezoid).xbr).read_unaligned() };
              let yt = unsafe { (&raw const (*trapezoid).yt).read_unaligned() };
              let yb = unsafe { (&raw const (*trapezoid).yb).read_unaligned() };
              draw_list
                .add_polyline(
                  vec![
                    transform(xbl, yb),
                    transform(xbr, yb),
                    transform(xtr, yt),
                    transform(xtl, yt),
                  ],
                  config.compass.background_color,
                )
                .filled(true)
                .build();
            }
          }
        }

        let markers_root = self.markers_root.load();

        // static markers
        let mut static_markers = markers_root.resolve_static_markers();
        static_markers.sort_by_key(|&marker| match marker {
          Marker::Circle { draw_priority, .. } => draw_priority.unwrap_or(0),
          Marker::Line { draw_priority, .. } => draw_priority.unwrap_or(0),
          _ => 0,
        });

        for marker in static_markers {
          match marker {
            Marker::Circle {
              x,
              y,
              radius,
              border_color,
              border_opacity,
              border_thickness,
              fill_color,
              fill_opacity,
              ..
            } => {
              let position = transform(*x, *y);
              let border_color = border_color.unwrap_or([1., 1., 1.]);
              let border_opacity = border_opacity.unwrap_or(1.);
              let border_thickness = border_thickness.unwrap_or(1.);
              let fill_color = fill_color.unwrap_or([1., 1., 1.]);
              let fill_opacity = fill_opacity.unwrap_or(0.);

              if fill_opacity > 0. {
                draw_list
                  .add_circle(
                    position,
                    radius * scale,
                    [fill_color[0], fill_color[1], fill_color[2], fill_opacity],
                  )
                  .filled(true)
                  .build();
              }

              if border_opacity > 0. && border_thickness > 0. {
                draw_list
                  .add_circle(
                    position,
                    radius * scale,
                    [border_color[0], border_color[1], border_color[2], border_opacity],
                  )
                  .thickness(border_thickness)
                  .build();
              }
            }
            Marker::Line {
              points,
              border_color,
              border_opacity,
              border_thickness,
              fill_color,
              fill_opacity,
              ..
            } => {
              let points = points.iter().map(|(x, y)| transform(*x, *y)).collect::<Vec<_>>();
              let border_color = border_color.unwrap_or([1., 1., 1.]);
              let border_opacity = border_opacity.unwrap_or(1.);
              let border_thickness = border_thickness.unwrap_or(1.);
              let fill_color = fill_color.unwrap_or([1., 1., 1.]);
              let fill_opacity = fill_opacity.unwrap_or(0.);

              if fill_opacity > 0. {
                draw_list
                  .add_polyline(
                    points.clone(),
                    [fill_color[0], fill_color[1], fill_color[2], fill_opacity],
                  )
                  .filled(true)
                  .build();
              }

              if border_opacity > 0. && border_thickness > 0. {
                draw_list
                  .add_polyline(
                    points,
                    [border_color[0], border_color[1], border_color[2], border_opacity],
                  )
                  .thickness(border_thickness)
                  .build();
              }
            }
            _ => {}
          }
        }

        // agent markers
        let mut agent_markers = vec![];
        for agent in agents.into_iter() {
          if agent.is_null() {
            continue;
          }
          let agent_id = unsafe { (&raw const (*agent).agent_id).read_unaligned() };
          let agent_x = unsafe { (&raw const (*agent).x).read_unaligned() };
          let agent_y = unsafe { (&raw const (*agent).y).read_unaligned() };
          let rotation_cos = unsafe { (&raw const (*agent).rotation_cos).read_unaligned() };
          let rotation_sin = unsafe { (&raw const (*agent).rotation_sin).read_unaligned() };

          let markers = markers_root
            .resolve_agent_markers(agent_id)
            .into_iter()
            .map(|marker| (marker, agent_x, agent_y, rotation_cos, rotation_sin));
          agent_markers.extend(markers);
        }

        agent_markers.sort_by_key(|(marker, ..)| marker.draw_priority.unwrap_or(0));

        for (marker, agent_x, agent_y, rotation_cos, rotation_sin) in agent_markers {
          let shape = marker.shape.unwrap_or(Shape::default());
          let size = marker.size.unwrap_or(50.);
          let border_color = marker.border_color.unwrap_or([0., 0., 0.]);
          let border_opacity = marker.border_opacity.unwrap_or(0.);
          let border_thickness = marker.border_thickness.unwrap_or(0.);
          let fill_color = marker.fill_color.unwrap_or([0., 0., 0.]);
          let fill_opacity = marker.fill_opacity.unwrap_or(1.);

          let draw_polyline_shape = |points: &[[f32; 2]]| {
            let points = points
              .iter()
              .map(|[x, y]| [x * rotation_cos - y * rotation_sin, x * rotation_sin + y * rotation_cos])
              .map(|[x, y]| transform(agent_x + size * x, agent_y + size * y))
              .collect::<Vec<_>>();

            if fill_opacity > 0. {
              draw_list
                .add_polyline(
                  points.clone(),
                  [fill_color[0], fill_color[1], fill_color[2], fill_opacity],
                )
                .filled(true)
                .build();
            }

            if border_opacity > 0. && border_thickness > 0. {
              draw_list
                .add_polyline(
                  points,
                  [border_color[0], border_color[1], border_color[2], border_opacity],
                )
                .thickness(border_thickness)
                .build();
            }
          };

          match shape {
            Shape::Circle => {
              let position = transform(agent_x, agent_y);
              let size = size * scale;

              if fill_opacity > 0. {
                draw_list
                  .add_circle(
                    position,
                    size,
                    [fill_color[0], fill_color[1], fill_color[2], fill_opacity],
                  )
                  .filled(true)
                  .build();
              }

              if border_opacity > 0. && border_thickness > 0. {
                draw_list
                  .add_circle(
                    position,
                    size,
                    [border_color[0], border_color[1], border_color[2], border_opacity],
                  )
                  .thickness(border_thickness)
                  .build();
              }
            }
            Shape::Square => draw_polyline_shape(models::shape::SQUARE),
            Shape::Teardrop => draw_polyline_shape(models::shape::TEARDROP),
            Shape::Triangle => draw_polyline_shape(models::shape::TRIANGLE),
          }
        }

        // TODO: shadow-step lines
      });

      // if io.want_capture_mouse {
      //   return config_changed;
      // }

      let is_mouse_over_compass =
        mouse_x >= min_bounds[0] && mouse_x <= max_bounds[0] && mouse_y >= min_bounds[1] && mouse_y <= max_bounds[1];

      if is_mouse_over_compass && ui.is_mouse_clicked(imgui::MouseButton::Left) {
        if ui.is_key_down(imgui::Key::LeftCtrl) || ui.is_key_down(imgui::Key::RightCtrl) {
          let [x, y] = un_transform(mouse_x, mouse_y);

          let mut agent_id = 0;
          let mut min_sqr_distance = 300. * 300.;
          for agent in self.gw.agent.agents().into_iter() {
            if agent.is_null() {
              continue;
            }

            let agent_x = unsafe { (&raw const (*agent).x).read_unaligned() };
            let agent_y = unsafe { (&raw const (*agent).y).read_unaligned() };

            let diff_x = agent_x - x;
            let diff_y = agent_y - y;

            let sqr_distance = diff_x * diff_x + diff_y * diff_y;
            if sqr_distance < min_sqr_distance {
              min_sqr_distance = sqr_distance;
              agent_id = unsafe { (&raw const (*agent).agent_id).read_unaligned() };
            }
          }

          if agent_id != 0 {
            self.gw.agent.change_target(agent_id as usize);
          }
        } else if ui.is_key_down(imgui::Key::LeftAlt) || ui.is_key_down(imgui::Key::RightAlt) {
          let [x, y] = un_transform(mouse_x, mouse_y);
          self.gw.player.move_to(x, y);
        }
      }

      let is_mouse_down = ui.is_mouse_down(imgui::MouseButton::Left);
      let is_shift_down = ui.is_key_down(imgui::Key::LeftShift) || ui.is_key_down(imgui::Key::RightShift);
      match self.shift {
        CompassShift::None => {
          if is_mouse_over_compass && is_mouse_down && is_shift_down {
            self.shift = CompassShift::Shifting {
              start_pos: [mouse_x, mouse_y],
            };
          }
        }
        CompassShift::Shifting { start_pos } => {
          if !is_mouse_down || !is_shift_down {
            self.shift = CompassShift::Shifted {
              timestamp: Instant::now(),
              x: mouse_x - start_pos[0],
              y: mouse_y - start_pos[1],
            };
          }
        }
        CompassShift::Shifted { timestamp, x, y } => {
          if is_mouse_over_compass && is_mouse_down && is_shift_down {
            self.shift = CompassShift::Shifting {
              start_pos: [mouse_x - x, mouse_y - y],
            };
          } else if timestamp.elapsed() > Duration::from_secs(10) {
            self.shift = CompassShift::None;
          }
        }
      }
    }

    config_changed
  }

  fn render_settings(&mut self, ui: &imgui::Ui, _textures: &HashMap<&str, TextureId>, config: &mut Config) -> bool {
    let mut config_updated = false;
    config_updated |= render::settings(ui, "Compass", &mut config.compass.enabled, || {
      if ui.color_edit4("Background color", &mut config.compass.background_color) {
        config_updated = true;
      }
    });

    config_updated
  }

  fn process_api_messages(&mut self, config: &mut Config, messages: &[ApiMessage]) -> bool {
    let mut config_changed = false;

    for message in messages {
      if let ApiMessage::Compass(message) = message {
        match message {
          CompassApiMessage::Enable => {
            config.compass.enabled = true;
            config_changed = true;
          }
          CompassApiMessage::Disable => {
            config.compass.enabled = false;
            config_changed = true;
          }
        }
      }
    }

    config_changed
  }
}

pub fn init(gw: Arc<Gw>, lua: mlua::Lua, cancel_token: CancellationToken) -> Result<Compass> {
  let markers_path = CONFIG_PATH.join("markers");
  std::fs::create_dir_all(&markers_path)?;

  let markers_root_path = markers_path.join("_.lua");
  let markers_root = Arc::new(ArcSwap::from_pointee(MarkerGroup::new(
    lua.clone(),
    markers_root_path.clone(),
  )));

  let (sender, on_file_event) = tokio::sync::watch::channel(());
  let mut debouncer = new_debouncer(Duration::from_millis(500), move |result| match result {
    Ok(_) => {
      sender.send_replace(());
    }
    Err(err) => {
      log::warn!("File watcher sent an error: {:?}.", err);
    }
  })?;
  debouncer.watcher().watch(&markers_path, RecursiveMode::Recursive)?;
  log::debug!("File watcher initialized.");

  let markers_root_ref = markers_root.clone();
  let hook_id = gw.ui.register_send_ui_message_hooks::<AgentNameTagUiMessage>(
    vec![
      gw.agent.show_agent_name_tag_ui_message_id,
      gw.agent.set_agent_name_tag_attributes_ui_message_id,
    ],
    move |message| {
      let agent_id = unsafe { (&raw const (*message).agent_id).read_unaligned() };
      let mut markers = markers_root_ref.load().resolve_agent_markers(agent_id);
      markers.sort_by_key(|marker| marker.draw_priority.unwrap_or(0));

      if let Some(text_color) = markers.into_iter().filter_map(|marker| marker.text_color).next_back() {
        unsafe {
          let text_color_ptr = &raw const (*message).text_color as *mut u32;
          let [r, g, b] = text_color;
          text_color_ptr.write_unaligned(color_to_argb_number([1., r, g, b]));
        }
      }
    },
  );

  let markers_root_ref = markers_root.clone();
  let _cancel_guard = cancel_token.clone().drop_guard();
  tokio::spawn(async move {
    let mut set = tokio::task::JoinSet::new();

    set.spawn(watch_files(
      markers_root_ref,
      lua.clone(),
      on_file_event,
      markers_root_path,
    ));

    cancel_token.cancelled().await;
    set.shutdown().await;
  });

  let gw_ref = gw.clone();
  Ok(Compass {
    _cleanup: Cleanup::new(move || {
      gw_ref.ui.deregister_send_ui_message_hook(&hook_id);
    }),
    _debouncer: Some(debouncer),
    markers_root,
    shift: CompassShift::None,
    gw,
    _cancel_guard,
  })
}
