import type { Theme } from "@core/theme";
import { looks } from "@/lib/explore";

/** All a chip or a tile needs of a side. */
type Side = Record<
  "background" | "foreground" | "muted" | "accentFill",
  string
>;
const sidesOf = (theme: Theme) =>
  looks(theme).toSorted((x) => (x.mode === "light" ? -1 : 1));

/**
 * A theme, in one of the sizes the whole site shares: docs/guide.md, "How a
 * theme is shown". Light is on the left; a theme with one side fills it all.
 */
export function ThemePreview(
  props:
    | { size: "chip" | "tile"; theme: Theme | Side[] }
    | { size: "card"; theme: Theme },
) {
  if (props.size === "card") return <Card theme={props.theme} />;
  const { size, theme } = props;
  const sides: Side[] = Array.isArray(theme)
    ? theme
    : sidesOf(theme).map(({ colors: c }) => ({
        background: c.background,
        foreground: c.foreground,
        muted: c.muted,
        accentFill: c.accentFill,
      }));
  return (
    <span className={`theme-${size}`} aria-hidden="true">
      {sides.map((c, i) => (
        <span key={i} style={{ background: c.background }}>
          <i style={{ background: c.foreground }} />
          {size === "tile" && <i style={{ background: c.muted }} />}
          <i style={{ background: c.accentFill }} />
        </span>
      ))}
    </span>
  );
}

function Card({ theme }: { theme: Theme }) {
  return (
    <span className="theme-card" aria-hidden="true">
      {sidesOf(theme).map(({ mode, colors: c }) => (
        <span
          key={mode}
          style={{ background: c.background, color: c.foreground }}
        >
          <span style={{ background: c.surface, borderColor: c.border }}>
            <b>Evening walk</b>
            <span style={{ color: c.muted }}>Today at 18:30</span>
            <span>
              <i
                style={{ background: c.accentFill, color: c.accentForeground }}
              >
                Join
              </i>
              <i style={{ background: c.background, borderColor: c.border }}>
                Skip
              </i>
            </span>
          </span>
          <code>
            <span style={{ color: c.syntaxComment }}>{"// tonight"}</span>
            {"\n"}
            <span style={{ color: c.syntaxKeyword }}>const</span> sky ={" "}
            <span style={{ color: c.syntaxString }}>&quot;dusk&quot;</span>
            {"\n"}
            <span style={{ color: c.syntaxFunction }}>paint</span>(sky,{" "}
            <span style={{ color: c.syntaxNumber }}>24</span>)
          </code>
        </span>
      ))}
    </span>
  );
}

/** A tile to pick, with its name under it. */
export function ThemeTile({
  theme,
  name,
  on,
  onClick,
}: {
  theme: Theme | Side[];
  name: string;
  on: boolean;
  onClick: () => void;
}) {
  return (
    <button
      className="theme-pick"
      title={name}
      aria-pressed={on}
      onClick={onClick}
    >
      <ThemePreview size="tile" theme={theme} />
      <span>{name}</span>
    </button>
  );
}
