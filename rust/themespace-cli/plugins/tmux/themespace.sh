#!/bin/sh
# ThemeSpace in tmux. `:themespace` opens a menu of the themes, and picking one changes
# every app in the group. The ThemeSpace hub writes this file.
program="@PROGRAM@"
self="@SELF@"
client=$1
from=${2:-0}
find=$3
all=$("$program" pick --app tmux --lines 2>&1) || {
  tmux display-message -c "$client" "ThemeSpace: $all"
  exit 0
}
rows=$(tmux display-message -c "$client" -p '#{client_height}')
# The menu's edge, the two rows around the themes, and the line below.
page=$((rows - 9))
[ "$page" -gt 18 ] && page=18
[ "$page" -lt 3 ] && page=3
# As commands of its own, since a name can hold anything.
menu=$(printf '%s\n' "$all" | VERSION="$(tmux display-message -p '#{version}')" FIND="$find" FROM="$from" PAGE="$page" PROGRAM="$program" SELF="$self" CLIENT="$client" awk -F '\t' '
  function quoted(text) { gsub(/["\\$]/, "\\\\&", text); return "\"" text "\"" }
  function plain(text) { gsub(/#/, "##", text); return text }
  BEGIN { find = tolower(ENVIRON["FIND"]); from = ENVIRON["FROM"] + 0; page = ENVIRON["PAGE"] + 0 }
  NR == 1 { light = $1; dark = $2; others = $3; next }
  # In the colors worn now, which come first. An older tmux has only its own.
  NR == 2 && ENVIRON["VERSION"] + 0 >= 3.4 {
    looks = " -s \"bg=" $4 ",fg=" $5 "\" -S \"bg=" $4 ",fg=" $6 "\" -H \"bg=" $6 ",fg=" $4 "\""
  }
  find == "" || index(tolower($2), find) { count++; if (count > from && count <= from + page) row[count] = $0 }
  END {
    title = others == "" ? "ThemeSpace" : "ThemeSpace, also changes " others
    printf "display-menu -c %s -x C -y C%s -T %s", quoted(ENVIRON["CLIENT"]), looks, quoted("#[align=centre] " plain(title) " ")
    again = "run-shell -b '\''\"" ENVIRON["SELF"] "\" \"" ENVIRON["CLIENT"] "\" "
    if (count == 0) printf " %s \"\" \"\"", quoted("-No theme by that name")
    for (i = from + 1; i <= from + page && i <= count; i++) {
      split(row[i], c, "\t")
      on = c[1] == light || c[1] == dark ? "● " : "  "
      look = "#[fg=" c[4] "]██#[fg=" c[5] "]██#[fg=" c[6] "]██#[default] " on plain(c[2])
      pick = "run-shell -b '\''\"" ENVIRON["PROGRAM"] "\" pick " c[1] " --app tmux >/dev/null'\''"
      printf " %s \"\" %s", quoted(look), quoted(pick)
    }
    printf " \"\""
    if (count > from + page) printf " \"More\" m %s", quoted(again (from + page) " \"" ENVIRON["FIND"] "\"'\''")
    if (from > 0) printf " \"Back\" b %s", quoted(again (from > page ? from - page : 0) " \"" ENVIRON["FIND"] "\"'\''")
    printf " \"Find…\" / %s\n", quoted("command-prompt -p \"Find a theme:\" { run-shell -b '\''\"" ENVIRON["SELF"] "\" \"" ENVIRON["CLIENT"] "\" 0 \"%%%\"'\'' }")
  }')
printf '%s\n' "$menu" | tmux source-file -
