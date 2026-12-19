---@type Split
split = {
  name = "Solo DoA",
  splits = {
    {
      name = "Cave",
      complete = function()
        return true
      end,
    },
    {
      name = "Rift",
      complete = function()
        return true
      end,
    },
    {
      name = "Darkness",
      complete = function()
        return true
      end,
    },
    {
      name = "Run to Foundry",
      complete = function()
        return true
      end,
    },
  },
  when = function()
    return gw.player.get_party_size() == 1
      and gw.player.get_primary_profession() == Profession.Ranger
      and gw.player.get_secondary_profession() == Profession.Assassin
  end,
}
