# 16 One Rust program: the CLI, and later the hub

**Unlocks:** the CLI without Node, and one tested place that changes apps' settings, which
the hub (14) then uses.

## Contract

- One program, `themespace`, in Rust (`rust/themespace-cli`). It replaces the TypeScript
  CLI, which was never published. Nothing is kept in both languages.
- Same commands, options, JSON shapes, exit codes, history and sign-in file, so what the
  old CLI applied can still be undone. `cli/README.md` holds the contract.
- The hub will be `themespace hub`, not a second program.
- Signing in stays the client `themespace-cli`, which the website calls "The themespace
  command". A sign-in from before keeps working if its token does.
- Deliberately different: a settings file that isn't text in UTF-8 is left alone (the old
  one would have damaged it), signing out while offline says 90 days, not 7, and
  `undo --yes --json` with nothing to undo prints JSON, not a sentence.

## Seams

- `web/lib/exporters.ts` stays the owner of every theme file. The program makes only the
  files of the apps it themes (Ghostty, VS Code, Zed, bat, tmux), and
  `web/lib/rust-fixtures.ts` writes what they must equal, byte for byte. For the other apps
  (slice 14) the website's own files come with it as templates, with a place for each color.
- Themes, codes, looking up and signing in come from the `themespace` crate.
- `cli/` keeps the tests that run the program from outside, and becomes the npm package (02).

## Verify

- `cli/tests` pass against the Rust program with only the path to it changed, before the
  TypeScript is removed.
- The generated files equal the website's for awkward names, one-mode themes, overrides
  and contrast.
- What the old CLI applied, the new one takes back.
