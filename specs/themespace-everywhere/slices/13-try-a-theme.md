# 13 Try a theme before keeping it, and copy one from a website

**Unlocks:** pick up a website's colors with the Companion, paste them in an app, and
see the app wear them, without an account, a network or saving anything. Agreed on
2026-12-22. The hub (slice 14) later replaces the pasting, and reuses the rest.

## Trying

- The app wears the theme everywhere, and a small bar at the bottom of the window says
  "Trying <name>" with **Go back** and **Keep**. It stays as the person moves between
  pages.
- Nothing is saved until **Keep**. Closing the app or reloading the page goes back.
- What's kept is exactly what was shown. A theme with only a dark half turns a light app
  dark while it's tried, and keeping it keeps that. A theme with both halves, or the half
  on screen, leaves System, Light or Dark alone.
- Using another theme, or starting to make one, goes back first. While a theme is being
  made nothing can be tried, so no work is lost: it says to save or close that first.
- The bar is drawn by whatever draws the floating editor, so an app that places the
  editor itself places the bar with it.

## Bringing one in

| What someone brings | What happens |
|---|---|
| One theme as JSON, pasted or as a file | The app wears it at once, with the bar |
| A code or a link | Its card shows first, with **Try it** and **Add** |
| Several themes in one file | They're added, as before |

A code or link shows its card because it doesn't say what it holds, and others can
make one. That's also why an app link (slice 14) will. **Add** adds and uses the theme,
as importing one did before. Signing in for a private code comes back to its card.
"Import themes" in the account menu only ever adds.

## Copying from a website

After "Pick up theme" the Companion has **Copy for app** beside Save. It copies the theme
as the same JSON as an app's "Copy as JSON", with the name that was typed. Copy CSS stays.
It sends nothing anywhere, and the JSON doesn't say which site it came from beyond the
name shown.

Colors only for now. Choosing colors, fonts or both comes later.

## Verify

- Shared fixture, checked in Rust and TypeScript: a dark-only, light-only and two-sided
  theme, tried in each mode.
- egui, GPUI and React: JSON is worn and not saved; Go back restores; Keep saves; a code
  shows its card first; the bar stays across pages; no trying during an edit.
- Companion: what it copies is read by the React package's own import.
- Pictures of the bar and the card, light and dark, wide and narrow, with fresh eyes.
