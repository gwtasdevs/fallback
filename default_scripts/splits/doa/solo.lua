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
      name = "Darkness",
      done = function()
        return true
      end,
    },
    {
      name = "Run to Foundry",
      done = function()
        return true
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
  },
  when = function()
    return gw.player.get_party_size() == 1
      and gw.player.get_primary_profession() == Profession.Ranger
      and gw.player.get_secondary_profession() == Profession.Assassin
  end,
}
