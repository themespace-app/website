import { extraRoles, presets, resolve, type Theme } from "../../web/lib/theme";
import { change, controls, worn } from "../src/core/controls";
import { editDraft, groups, roles, setColor } from "../src/core/draft";
import { add, adopt, choose, defaultSettings } from "../src/core/settings";

export const fixtureFile = new URL(
  "../../rust/themespace/tests/fixtures/settings.json",
  import.meta.url,
);
export const nord = presets.find((t) => t.id === "nord")!;
export const mine = (id: string, more: Partial<Theme> = {}): Theme => ({
  ...structuredClone(nord),
  id,
  name: "Mine",
  ...more,
});
/** `nord` without its light version. */
export const darkOnly = (id: string) => mine(id, { modes: { dark: nord.modes.dark } });

const withOnly = (halves: readonly ("light" | "dark")[]) =>
  mine("tried", { defaultAppearance: halves[0], modes: Object.fromEntries(halves.map((a) => [a, nord.modes[a]])) });

/** Settings with something in every part, and what the Rust crate must make of them. */
export function fixture(): string {
  let settings = add(defaultSettings, { theme: mine("mine"), code: "KQMXHTZR", private: true }).settings;
  settings = choose(settings, presets.find((t) => t.id === "dracula")!, "light");
  settings = { ...settings, mode: "dark" };
  for (const control of controls)
    settings = change(settings, control, control.min + control.step);
  // Every colour a theme can set, so an edit shows which ones follow it.
  const full = (theme: Theme) => {
    const overrides = Object.fromEntries(
      Object.entries(resolve(theme, "dark")).filter(([name]) => extraRoles.includes(name)),
    );
    return { ...theme, modes: { dark: { ...theme.modes.dark!, overrides } } };
  };
  const theme = full(nord);
  return (
    JSON.stringify(
      {
        settings,
        colors: {
          light: resolve(worn(settings, "light"), "light"),
          dark: resolve(worn(settings, "dark"), "dark"),
        },
        controls: controls.map(({ key: _, ...control }) => control),
        groups,
        // Which mode an app is in after taking a theme with these halves.
        adopted: ([["light"], ["dark"], ["light", "dark"]] as const).flatMap((halves) =>
          (["system", "light", "dark"] as const).flatMap((mode) =>
            [false, true].map((systemIsDark) => ({
              halves,
              mode,
              systemIsDark,
              becomes: adopt({ ...defaultSettings, mode }, { theme: withOnly(halves) }, systemIsDark)
                .settings.mode,
            })),
          ),
        ),
        edits: {
          theme,
          results: roles.map((role) => ({
            label: role.label,
            palette: setColor(editDraft(theme), role, "dark", "#123456").theme.modes.dark,
          })),
        },
      },
      null,
      1,
    ) + "\n"
  );
}
