use std::{path::PathBuf, sync::Arc};

use arc_swap::ArcSwap;

use super::super::models::marker_group::MarkerGroup;

pub async fn watch_files(
  markers_root: Arc<ArcSwap<MarkerGroup>>,
  lua: mlua::Lua,
  mut on_file_event: tokio::sync::watch::Receiver<()>,
  markers_root_path: PathBuf,
) {
  log::debug!("watching for file changes");

  while on_file_event.changed().await.is_ok() {
    // TODO: only update the necessary groups to improve performance
    log::info!("Root marker group modified; reloading.");

    let updated_root = MarkerGroup::new(lua.clone(), markers_root_path.clone());

    markers_root.store(Arc::new(updated_root));
  }

  log::debug!("stopped watching for file changes");
}
