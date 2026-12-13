use std::sync::Arc;

use crate::{
  fb::{Fb, models},
  lua, lua_annotations, lua_enum,
};

// This API can be used to make changes to the Fallback modules, and works asynchronously.
// It cannot be used to retrieve info about the modules, except in an async manner using a oneshot channel.

lua_enum!(models::ConsumableId, u32, "Consumable");

lua!(|fb_api: Arc<Fb>| {
  fb = {
    compass = {
      enable = async || -> Result<()> {
        fb_api.compass.enable();
        Ok(())
      },
      disable = async || -> Result<()> {
        fb_api.compass.disable();
        Ok(())
      },
    },
    consumables = {
      arm = async || -> Result<()> {
        fb_api.consumables.arm();
        Ok(())
      },
      disarm = async || -> Result<()> {
        fb_api.consumables.disarm();
        Ok(())
      },
      enable = async |consumable_id: models::ConsumableId| -> Result<()> {
        fb_api.consumables.enable_by_id(consumable_id);
        Ok(())
      },
      disable = async |consumable_id: models::ConsumableId| -> Result<()> {
        fb_api.consumables.disable_by_id(consumable_id);
        Ok(())
      },
    },
  }
});
