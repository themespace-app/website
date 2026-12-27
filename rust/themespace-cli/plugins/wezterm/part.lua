
-- ThemeSpace in the command palette. Picking a theme changes every app in the group.
local program = "@PROGRAM@"
local swatches = { "background", "surface", "muted", "accent", "syntaxString", "syntaxKeyword", "syntaxNumber" }

local function run(window, ...)
  local ok, out, err = wezterm.run_child_process({ program, "pick", "--app", "wezterm", ... })
  if not ok then
    window:toast_notification("ThemeSpace", err ~= "" and err or "The hub's program isn't at " .. program .. " any more.", nil, 5000)
  end
  return ok and out
end

local function list(mode)
  return wezterm.action_callback(function(window, pane)
    local text = run(window, "--json")
    if not text then
      return
    end
    local all = wezterm.json_parse(text)
    local choices = {}
    for _, theme in ipairs(all.themes) do
      local colors = mode == "both" and (theme.dark or theme.light) or theme[mode]
      if colors then
        local on = theme.id == all.light or theme.id == all.dark
        local label = {}
        for _, name in ipairs(swatches) do
          -- Both, as the chosen row swaps them.
          label[#label + 1] = { Foreground = { Color = colors[name] } }
          label[#label + 1] = { Background = { Color = colors[name] } }
          label[#label + 1] = { Text = "██" }
        end
        label[#label + 1] = "ResetAttributes"
        label[#label + 1] = { Text = (on and "  ● " or "    ") .. theme.name }
        choices[#choices + 1] = { id = theme.id, label = wezterm.format(label) }
      end
    end
    local others = #all.others > 0 and " Also changes " .. table.concat(all.others, ", ") .. "." or ""
    window:perform_action(
      wezterm.action.InputSelector({
        title = "ThemeSpace",
        choices = choices,
        fuzzy = true,
        description = "Pick a theme." .. others .. " Enter puts it on, Esc leaves.",
        fuzzy_description = "Pick a theme." .. others .. " Find: ",
        action = wezterm.action_callback(function(window, _, id)
          if id then
            run(window, id, "--mode", mode)
          end
        end),
      }),
      pane
    )
  end)
end

if wezterm.gui then
  wezterm.on("augment-command-palette", function()
    return {
      { brief = "ThemeSpace: Themes", icon = "md_palette", action = list("both") },
      { brief = "ThemeSpace: Theme for light mode", icon = "md_palette", action = list("light") },
      { brief = "ThemeSpace: Theme for dark mode", icon = "md_palette", action = list("dark") },
    }
  end)
end
