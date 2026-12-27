-- ThemeSpace in Neovim. `:ThemeSpace` lists the themes, and picking one changes every
-- app in the group. The ThemeSpace hub writes this file.
if vim.g.loaded_themespace or vim.fn.has("nvim-0.10") == 0 then
  return
end
vim.g.loaded_themespace = 1

local program = "@PROGRAM@"
local app = "neovim"
local modes = { "both", "light", "dark" }
local swatches = { "background", "surface", "muted", "accent", "syntaxString", "syntaxKeyword", "syntaxNumber" }
local space = vim.api.nvim_create_namespace("themespace")

local function run(args, done)
  local ok = pcall(
    vim.system,
    vim.list_extend({ program, "pick", "--app", app }, args),
    { text = true },
    vim.schedule_wrap(function(out)
      if out.code == 0 then
        return done(out.stdout)
      end
      vim.notify("ThemeSpace: " .. vim.trim(out.stderr), vim.log.levels.ERROR)
    end)
  )
  if not ok then
    vim.notify("ThemeSpace: the hub's program isn't at " .. program .. " any more.", vim.log.levels.ERROR)
  end
end

--- The half of a theme to show: the one asked for, or the one it has.
local function half(theme, mode)
  local function of(name)
    return theme[name] ~= vim.NIL and theme[name] or nil
  end
  if mode ~= "both" then
    return of(mode)
  end
  return of(vim.o.background) or of("dark") or of("light")
end

local function open(all)
  local mode, shown = 1, {}
  local buf = vim.api.nvim_create_buf(false, true)
  vim.bo[buf].bufhidden = "wipe"
  vim.bo[buf].filetype = "themespace"
  local width = math.min(56, vim.o.columns - 4)
  local height = math.max(4, math.min(20, vim.o.lines - 6))
  local win = vim.api.nvim_open_win(buf, true, {
    relative = "editor",
    width = width,
    height = height,
    row = math.floor((vim.o.lines - height) / 2) - 1,
    col = math.floor((vim.o.columns - width) / 2),
    style = "minimal",
    border = "rounded",
    title = " ThemeSpace ",
    title_pos = "center",
  })
  vim.wo[win].cursorline = true
  vim.wo[win].winfixbuf = true

  local others = ""
  if #all.others > 0 then
    others = "  Also changes " .. table.concat(all.others, ", ")
  end

  local function frame()
    local name = modes[mode]
    local for_mode = name == "both" and "light and dark" or name
    vim.api.nvim_win_set_config(win, {
      footer = { { (" ⏎ put on · ⇥ for %s · / find · q close "):format(for_mode), "FloatFooter" } },
      footer_pos = "center",
    })
  end

  --- The window looks like the theme under the cursor.
  local function preview()
    local theme = shown[vim.api.nvim_win_get_cursor(win)[1]]
    local c = theme and half(theme, modes[mode])
    if not c then
      return
    end
    local own = vim.api.nvim_create_namespace("themespace.window")
    local function set(name, look)
      vim.api.nvim_set_hl(own, name, look)
    end
    set("NormalFloat", { fg = c.foreground, bg = c.background })
    set("Normal", { fg = c.foreground, bg = c.background })
    set("FloatBorder", { fg = c.accent, bg = c.background })
    set("FloatTitle", { fg = c.accent, bg = c.background, bold = true })
    set("FloatFooter", { fg = c.muted, bg = c.background })
    set("CursorLine", { bg = c.hover })
    set("WinBar", { fg = c.muted, bg = c.background })
    set("WinBarNC", { fg = c.muted, bg = c.background })
    set("ThemeSpaceOn", { fg = c.accent })
    for i, one in ipairs(shown) do
      local colors = half(one, modes[mode])
      for j, name in ipairs(swatches) do
        set(("ThemeSpace%d_%d"):format(i, j), { fg = colors[name], bg = c.background })
      end
    end
    vim.api.nvim_win_set_hl_ns(win, own)
  end

  local function draw()
    shown = vim.tbl_filter(function(theme)
      return half(theme, modes[mode]) ~= nil
    end, all.themes)
    local lines = {}
    for i, theme in ipairs(shown) do
      local worn = {}
      if theme.id == all.light then
        worn[#worn + 1] = "light"
      end
      if theme.id == all.dark then
        worn[#worn + 1] = "dark"
      end
      lines[i] = ("  %s %s"):format(#worn > 0 and "●" or " ", theme.name)
    end
    vim.bo[buf].modifiable = true
    vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
    vim.bo[buf].modifiable = false
    vim.api.nvim_buf_clear_namespace(buf, space, 0, -1)
    for i, line in ipairs(lines) do
      local colors = {}
      for j = 1, #swatches do
        colors[j] = { "██", ("ThemeSpace%d_%d"):format(i, j) }
      end
      colors[#colors + 1] = { " " }
      vim.api.nvim_buf_set_extmark(buf, space, i - 1, 0, { virt_text = colors, virt_text_pos = "right_align" })
      if line:find("●", 1, true) then
        vim.api.nvim_buf_set_extmark(buf, space, i - 1, 2, { end_col = 5, hl_group = "ThemeSpaceOn" })
      end
    end
    if others ~= "" then
      vim.wo[win].winbar = others:gsub("%%", "%%%%")
    end
    frame()
    preview()
  end

  local function map(key, act)
    vim.keymap.set("n", key, act, { buffer = buf, nowait = true, silent = true })
  end
  local function close()
    pcall(vim.api.nvim_win_close, win, true)
  end
  map("q", close)
  map("<Esc>", close)
  map("<Tab>", function()
    local theme = shown[vim.api.nvim_win_get_cursor(win)[1]]
    mode = mode % #modes + 1
    draw()
    for i, one in ipairs(shown) do
      if theme and one.id == theme.id then
        vim.api.nvim_win_set_cursor(win, { i, 0 })
      end
    end
    preview()
  end)
  map("<CR>", function()
    local theme = shown[vim.api.nvim_win_get_cursor(win)[1]]
    close()
    if theme then
      run({ theme.id, "--mode", modes[mode] }, function() end)
    end
  end)
  vim.api.nvim_create_autocmd("CursorMoved", { buffer = buf, callback = preview })
  vim.api.nvim_create_autocmd("BufLeave", { buffer = buf, once = true, callback = vim.schedule_wrap(close) })
  draw()
end

vim.api.nvim_create_user_command("ThemeSpace", function()
  run({ "--json" }, function(text)
    open(vim.json.decode(text))
  end)
end, { desc = "Pick a theme for Neovim and its group" })
