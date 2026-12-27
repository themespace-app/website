-- ThemeSpace in micro. `themespace` on its command line (Ctrl-e) lists the themes, and
-- picking one changes every app in the group. The ThemeSpace hub writes this file.
VERSION = "1.0.0"

local micro = import("micro")
local buffer = import("micro/buffer")
local config = import("micro/config")
local shell = import("micro/shell")
local os = import("os")
local time = import("time")

local program = "@PROGRAM@"
local settings = config.ConfigDir .. "/settings.json"
local themes, list, last = {}, nil, nil

local function call(args)
  local text, failed = shell.ExecCommand(program, "pick", "--app", "micro", unpack(args))
  if failed ~= nil then
    micro.InfoBar():Error("ThemeSpace: " .. text:gsub("%s+$", ""))
    return nil
  end
  return text
end

local function read()
  local text = call({ "--lines" })
  if not text then
    return nil
  end
  local worn = nil
  themes = {}
  for line in text:gmatch("[^\n]+") do
    local parts = {}
    for part in (line .. "\t"):gmatch("([^\t]*)\t") do
      parts[#parts + 1] = part
    end
    if worn == nil then
      worn = { light = parts[1], dark = parts[2], others = parts[3] }
    else
      themes[#themes + 1] = { id = parts[1], name = parts[2], has = parts[3] }
    end
  end
  return worn
end

local function stamp(path)
  local about, failed = os.Stat(path)
  return failed == nil and about:ModTime():UnixNano() or 0
end

-- It only knows the colors that were there when it started, and shows its default for
-- any other.
local function knows(scheme)
  local all = config.ListRuntimeFiles(config.RTColorscheme)
  for i = 1, #all do
    if all[i] == scheme then
      return true
    end
  end
  return false
end

-- An open one wears a new theme by itself: another one in its settings, or the same one
-- in other colors.
local function changed()
  local asked = io.open(settings)
  if not asked then
    return
  end
  local scheme = asked:read("*a"):match('"colorscheme"%s*:%s*"([^"]+)"') or "default"
  asked:close()
  local now = scheme .. stamp(config.ConfigDir .. "/colorschemes/" .. scheme .. ".micro")
  if last ~= nil and now ~= last and knows(scheme) then
    config.SetGlobalOption("colorscheme", "default")
    config.SetGlobalOption("colorscheme", scheme)
  end
  last = now
end

local function watch()
  changed()
  micro.After(time.ParseDuration("1s"), watch)
end

local function put_on(id)
  if call({ id }) then
    changed()
  end
end

local function close()
  local pane = list
  list = nil
  if pane then
    pane:ForceQuit()
  end
end

local function open(bp, args)
  if #args > 0 then
    if read() then
      put_on(args[1])
    end
    return
  end
  local worn = read()
  if not worn then
    return
  end
  local lines = {}
  for i, theme in ipairs(themes) do
    local on = theme.id == worn.light or theme.id == worn.dark
    lines[i] = (on and "● " or "  ") .. theme.name .. (theme.has ~= "both" and "  (only " .. theme.has .. ")" or "")
  end
  local shown = buffer.NewBuffer(table.concat(lines, "\n"), "ThemeSpace")
  shown.Type.Scratch = true
  shown.Type.Readonly = true
  shown:SetOptionNative("ruler", false)
  shown:SetOptionNative("statusformatr", "")
  shown:SetOptionNative("statusformatl", "Enter puts it on, Ctrl-f finds, Ctrl-q closes" .. (worn.others ~= "" and ". Also changes " .. worn.others or ""))
  list = bp:HSplitBuf(shown)
end

function preInsertNewline(bp)
  if list == nil or bp ~= list then
    return true
  end
  local theme = themes[bp.Cursor.Y + 1]
  close()
  if theme then
    put_on(theme.id)
  end
  return false
end

function preQuit(bp)
  if list ~= nil and bp == list then
    list = nil
  end
  return true
end

function init()
  config.MakeCommand("themespace", open, config.NoComplete)
  watch()
end
