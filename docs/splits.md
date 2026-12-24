# Splits
Each folder represents a group, and each individual `.lua` file represents a specific run. A file called `_.lua` can be created to change settings for the group:

* `enabled` - set to false to disable all runs nested inside this folder.
* `name` - the name to display in the Fallback settings window. If omitted, the folder name is used.
* `when` - a function that can return `false` to indicate that all runs nested inside should not be activated.

## Run
A run is defined by a `.lua` file and contains:

* `enabled` - set to false to disable the run.
* `name` - the name to display in the Fallback settings window. If omitted, the file name is used.
* `segments` - a list of the segments for this run.
* `when` - if this function returns `true`, a new attempt for this run will be activated when zoning into the explorable.

### Segment
Each segment has:

* `name` - the name of this segment.
* `done` - a function that returns `true` when the segment is complete.

## Attempts
For a run in `<run>.lua`, the times for each attempt get stored alongside in `<run>_attempts.yml`. Modifications to the lua file e.g. changing the number of segments will create a separation, and personal best times etc. will start fresh. The lua definition at the time of the run is saved inside `<run>_attempts.yml` to make it easy to go back and make sense of attempts made with an old run definition.

## Examples
Folder structure:

```
splits/
├── doa/
│   ├── _.lua
│   ├── duo.lua
│   ├── duo_attempts.yml
│   ├── solo.lua
│   └── solo_attempts.yml
└── uw/
    ├── _.lua
    ├── solo.lua
    └── solo_attempts.yml
```

### `splits/doa/_.lua`
```lua
---@type SplitGroup
split_group = {
  when = function()
    return gw.map.get_map_id() == Map.DomainOfAnguish
  end
}
```

### `splits/doa/solo.lua`
```lua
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
    ...,
    {
      name = "Inside City (left)",
      done = function()
        if gw.player.distance_from(-4600, -16000) > 1700 then
          return false
        end

        local ignored_names = {
          ["Famine"] = true
          ["Quickening Zephyr"] = true
          ["Mind Tormentor"] = true
          ["Soul Tormentor"] = true
          ["Water Tormentor"] = true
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
    ...
  },
  when = function()
    return gw.player.get_party_size() == 1
      and gw.player.get_primary_profession() == Profession.Ranger
      and gw.player.get_secondary_profession() == Profession.Assassin
  end,
}
```

### `splits/doa/solo_attempts.yml`
```yml
runs:
  - timestamp: "2026-12-20T15:30:00Z"
    lua: |
      segments = {
        {
          name = "Cave",
          done = function()
            return gw.quest.is_completed("To the Rescue!")
          end,
        },
        ...
      }
    attempts:
      - timestamp: "2026-12-20T15:30:00Z"
        splits: [240000, 120000, ...]
      - timestamp: "2026-12-21T10:00:00Z"
        splits: [230000, 110000, ...]
      - ...
  - timestamp: "2026-10-20T15:30:00Z"
    lua: |
      ... an older run definition
    attempts:
      - timestamp: "2026-10-21T15:30:00Z"
        splits: [240000, 120000, ...]

```
