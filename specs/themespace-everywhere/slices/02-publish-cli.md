# 02 The CLI can be installed from npm, or on its own

**Unlocks:** `npx themespace`, `npm i -g themespace`, a download that needs no Node, and
hashstack can install it as a pinned requirement
(`install: { npm: "themespace", version: "x.y.z" }`).

## Contract

- The program is slice 16's. npm's `themespace` (free on npm as of 2026-12-22) is a small
  launcher with one optional dependency per system, each holding the ready-made program,
  as esbuild and Biome do. No script runs at install.
- The first release is `0.2.0`, and `themespace --version` prints it.
- A computer there's no program for is told so, with the `cargo install` command.
- `.github/workflows/cli-release.yml` builds and tests on each system when a `cli-v*` tag
  is pushed, publishes with provenance, and attaches the programs to a GitHub release.
- The README says how to install it and drops "It isn't published".

## Verify

- `npm pack --dry-run` lists only the launcher, README, LICENSE and `package.json`.
- Install the packed tarballs into a throwaway prefix and run `themespace --version` and
  `themespace apps`.
- The workflow passes with `npm publish --dry-run`.

## To find out first

- Linux: whether a static (musl) build works on every distribution, so one is enough.
- What unsigned programs run into on macOS and Windows.

## Needs the owner

- The npm account, the names for the per-system packages, and the publishing secret.
- A yes before the first real publish. Nothing is published by this slice until then.
