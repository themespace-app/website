" ThemeSpace in Vim. `:ThemeSpace` lists the themes, and picking one changes every app
" in the group. The ThemeSpace hub writes this file.
if exists("g:loaded_themespace") || !has("popupwin") || !has("job") || !exists("*json_decode")
  finish
endif
let g:loaded_themespace = 1

let s:program = "@PROGRAM@"
let s:modes = ["both", "light", "dark"]
let s:swatches = ["background", "surface", "muted", "accent", "syntaxString", "syntaxKeyword", "syntaxNumber"]

function s:Say(channel, text) abort
  echohl ErrorMsg | echomsg "ThemeSpace: " .. a:text | echohl None
endfunction

function s:Run(args, done) abort
  if !executable(s:program)
    return s:Say(0, "the hub's program isn't at " .. s:program .. " any more.")
  endif
  let said = []
  call job_start([s:program, "pick", "--app", "vim"] + a:args, {
        \ "out_cb": {_, line -> add(said, line)},
        \ "err_cb": function("s:Say"),
        \ "close_cb": {_ -> a:done(join(said, "\n"))},
        \ })
endfunction

function s:Half(theme) abort
  let mode = s:modes[s:mode]
  if mode !=# "both"
    return a:theme[mode]
  endif
  " What the hub's colors took the terminal for, as Vim itself often can't tell.
  let on = get(g:, "themespace_mode", &background)
  return type(a:theme[on]) == v:t_dict ? a:theme[on] : a:theme[on ==# "dark" ? "light" : "dark"]
endfunction

" Without true color, the nearest it has.
function s:Color(name, back, front) abort
  execute "highlight clear" a:name
  execute "highlight" a:name "guibg=" .. a:back "guifg=" .. a:front
endfunction

function s:Draw() abort
  let find = tolower(s:find)
  let s:shown = filter(copy(s:all.themes),
        \ {_, theme -> type(s:Half(theme)) == v:t_dict && stridx(tolower(theme.name), find) >= 0})
  let s:at = max([0, min([s:at, len(s:shown) - 1])])
  let rows = max([4, min([16, &lines - 10])])
  let from = max([0, min([s:at - rows / 2, len(s:shown) - rows])])
  let width = 52
  let lines = [{"text": "> " .. s:find .. "▏"}]
  if empty(s:shown)
    call add(lines, {"text": "  No theme by that name"})
  else
    let c = s:Half(s:shown[s:at])
    call s:Color("ThemeSpace", c.background, c.foreground)
    call s:Color("ThemeSpaceEdge", c.background, c.accent)
    call s:Color("ThemeSpaceQuiet", c.background, c.muted)
    call s:Color("ThemeSpaceAt", c.hover, c.foreground)
  endif
  for i in range(from, min([from + rows, len(s:shown)]) - 1)
    let theme = s:shown[i]
    let worn = theme.id ==# s:all.light || theme.id ==# s:all.dark
    let text = " " .. (worn ? "●" : " ") .. " " .. theme.name
    let text ..= repeat(" ", width - 15 - strdisplaywidth(text))
    let props = i == s:at ? [{"col": 1, "length": len(text) + 1, "type": "ThemeSpaceAt"}] : []
    let col = len(text) + 1
    for j in range(len(s:swatches))
      let color = "ThemeSpace" .. (i - from) .. "_" .. j
      execute "highlight" color "guifg=" .. s:Half(theme)[s:swatches[j]] "guibg=" .. s:Half(theme)[s:swatches[j]]
      if empty(prop_type_get(color))
        call prop_type_add(color, {"highlight": color, "priority": 20})
      endif
      call add(props, {"col": col, "length": 2, "type": color})
      let col += 2
    endfor
    call add(lines, {"text": text .. repeat(" ", 2 * len(s:swatches)), "props": props})
  endfor
  let mode = s:modes[s:mode] ==# "both" ? "light and dark" : s:modes[s:mode]
  call add(lines, {"text": ""})
  if !empty(s:all.others)
    call add(lines, {"text": " Also changes " .. join(s:all.others, ", "), "props": [{"col": 1, "length": 200, "type": "ThemeSpaceQuiet"}]})
  endif
  call add(lines, {"text": " Enter puts on · Tab: for " .. mode, "props": [{"col": 1, "length": 200, "type": "ThemeSpaceQuiet"}]})
  call popup_settext(s:popup, lines)
endfunction

function s:Key(popup, key) abort
  if a:key ==# "\<Esc>" || a:key ==# "\<C-c>"
    call popup_close(a:popup)
  elseif a:key ==# "\<CR>"
    let theme = get(s:shown, s:at, {})
    call popup_close(a:popup)
    if !empty(theme)
      call s:Run([theme.id, "--mode", s:modes[s:mode]], {_ -> s:Look()})
    endif
  else
    if a:key ==# "\<Down>" || a:key ==# "\<C-n>"
      let s:at += 1
    elseif a:key ==# "\<Up>" || a:key ==# "\<C-p>"
      let s:at -= 1
    elseif a:key ==# "\<PageDown>"
      let s:at += 10
    elseif a:key ==# "\<PageUp>"
      let s:at -= 10
    elseif a:key ==# "\<Tab>"
      let s:mode = (s:mode + 1) % 3
    elseif a:key ==# "\<BS>"
      let [s:find, s:at] = [strcharpart(s:find, 0, strchars(s:find) - 1), 0]
    elseif a:key =~# '^[[:print:]]$'
      let [s:find, s:at] = [s:find .. a:key, 0]
    else
      return 1
    endif
    call s:Draw()
  endif
  return 1
endfunction

" It has to know these before they have colors.
for s:name in ["ThemeSpace", "ThemeSpaceEdge", "ThemeSpaceQuiet", "ThemeSpaceAt"]
  execute "highlight default link" s:name "Normal"
endfor

" At once, though the colors look for it by themselves too.
function s:Look() abort
  if get(g:, "colors_name", "") ==# "themespace"
    colorscheme themespace
    redraw
  endif
endfunction

function s:Open(text) abort
  if empty(a:text)
    return
  endif
  let s:all = json_decode(a:text)
  let [s:mode, s:find, s:at] = [0, "", 0]
  let s:popup = popup_create("", {
        \ "title": " ThemeSpace ",
        \ "border": [],
        \ "borderchars": ["─", "│", "─", "│", "╭", "╮", "╯", "╰"],
        \ "highlight": "ThemeSpace",
        \ "borderhighlight": ["ThemeSpaceEdge"],
        \ "minwidth": 52,
        \ "maxwidth": 52,
        \ "wrap": 0,
        \ "mapping": 0,
        \ "filter": function("s:Key"),
        \ })
  for name in ["ThemeSpaceAt", "ThemeSpaceQuiet"]
    if empty(prop_type_get(name))
      call prop_type_add(name, {"highlight": name, "priority": 10})
    endif
  endfor
  call s:Draw()
endfunction

command ThemeSpace call s:Run(["--json"], function("s:Open"))
