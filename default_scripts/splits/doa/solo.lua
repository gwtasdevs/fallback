---@type SplitRun
split_run = {
  name = "Solo DoA",
  segments = {
    {
      name = "Cave",
      done = function()
        return gw.quest.is_completed("To the Rescue!")
      end,
    },
    {
      name = "Rift",
      done = function()
        return gw.quest.is_completed("The Rifts Between Us")
      end,
    },
    {
      name = "Deathbringer",
      done = function()
        return gw.quest.is_completed("Deathbringer Company")
      end,
    },
    {
      name = "Darkness",
      done = function()
        return gw.quest.is_doa_gloom_completed()
      end,
    },
    {
      name = "Run to Foundry",
      done = function()
        return gw.quest.is_started("The Foundry of Failed Creations")
      end,
    },
    {
      name = "Rooms 1-3",
      done = function()
        return gw.map.is_door_open(Door.DoA.Foundry_r3_r4)
      end,
    },
    {
      name = "Room 4",
      done = function()
        return gw.map.is_door_open(Door.DoA.Foundry_r4_r5)
      end,
    },
    {
      name = "Room 5",
      done = function()
        return gw.quest.is_doa_foundry_completed()
      end,
    },
    {
      name = "Run to City",
      done = function()
        return gw.quest.is_started("The City of Torc'qua")
      end,
    },
    {
      name = "Outside City",
      done = function()
        return gw.map.is_door_open(Door.DoA.City_wall)
      end,
    },
    {
      name = "Inside City (left)",
      done = function()
        if gw.player.distance_from(-4600, -16000) > 1700 then
          return false
        end

        local ignored_names = {
          ["Famine"] = true,
          ["Quickening Zephyr"] = true,
          ["Mind Tormentor"] = true,
          ["Soul Tormentor"] = true,
          ["Water Tormentor"] = true,
        }

        local remaining_enemies = gw.agent.count(function(agent)
          return agent.is_enemy
            and not agent.is_dead
            and gw.player.distance_from(agent.x, agent.y) < 1500
            and not ignored_names[agent.name]
        end)

        return remaining_enemies == 0
      end,
    },
    {
      name = "Inside City (right)",
      done = function()
        return gw.quest.is_doa_city_completed()
      end,
    },
    {
      name = "Run to Veil",
      done = function()
        return gw.quest.is_started("Breaching the Stygian Veil")
      end,
    },
    {
      name = "360",
      done = function()
        return gw.quest.has_completed_objective(
          "Breaching the Stygian Veil",
          "Defeat the approaching demon hordes."
        )
      end,
    },
    {
      name = "Ranger Lord",
      done = function()
        return gw.quest.has_objective(
          "Breaching the Stygian Veil",
          "Destroy the Demon Underlords to release the magical bindings placed on the entrance to the spawning tunnels. 1 of 2 Demon Underlords remain."
        )
      end,
    },
    {
      name = "Dervish Lord",
      done = function()
        return gw.quest.is_completed("Breaching the Stygian Veil")
      end,
    },
    {
      name = "Lords",
      done = function()
        return gw.quest.is_completed("Brood Wars")
      end,
    },
    {
      name = "Tendrils",
      done = function()
        return gw.quest.is_doa_veil_completed()
      end,
    },
  },
  when = function()
    return gw.player.get_party_size() == 1
      and gw.player.get_primary_profession() == Profession.Ranger
      and gw.player.get_secondary_profession() == Profession.Assassin
      and gw.player.distance_from(16034, 1244) <= 500 -- only if starting in gloom
  end,
}
