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
      enable = async |consumable_id: Option<models::ConsumableId>| -> Result<()> {
        if let Some(consumable_id) = consumable_id {
          fb_api.consumables.enable_by_id(consumable_id);
        } else {
          fb_api.consumables.enable();
        }

        Ok(())
      },
      disable = async |consumable_id: Option<models::ConsumableId>| -> Result<()> {
        if let Some(consumable_id) = consumable_id {
          fb_api.consumables.disable_by_id(consumable_id);
        } else {
          fb_api.consumables.disable();
        }

        Ok(())
      },
    },
  }
});
