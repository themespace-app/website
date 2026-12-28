import { resolve, type Appearance, type Theme } from "@core/theme";

type Colors = {
  background: string;
  foreground: string;
  muted: string;
  accentFill: string;
};
export const halfColors = (theme: Theme) =>
  (["light", "dark"] as Appearance[]).map((mode) => {
    const c = resolve(
      theme,
      theme.modes[mode] ? mode : theme.defaultAppearance,
    );
    return {
      background: c.background,
      foreground: c.foreground,
      muted: c.muted,
      accentFill: c.accentFill,
    };
  });
/** Only the sides a theme really has, light first. */
export const ownHalves = (theme: Theme) =>
  halfColors(theme).filter((_, i) => theme.modes[i ? "dark" : "light"]);
/** A theme at a glance: its light half beside its dark one, as in the hub. */
export function ThemeHalf({ halves }: { halves: Colors[] }) {
  return (
    <span className="theme-half" aria-hidden="true">
      {halves.map((c, i) => (
        <span key={i} style={{ background: c.background }}>
          <i style={{ background: c.foreground }} />
          <i style={{ background: c.muted }} />
          <i style={{ background: c.accentFill }} />
        </span>
      ))}
    </span>
  );
}
