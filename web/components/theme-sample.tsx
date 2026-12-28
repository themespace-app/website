import { looks } from "@/lib/explore";
import type { Theme } from "@core/theme";

/** A small piece of an app in each side a theme has, light on the left. */
export function ThemeSample({ theme }: { theme: Theme }) {
  const sides = looks(theme).toSorted((x) => (x.mode === "light" ? -1 : 1));
  return (
    <span className="theme-sample" aria-hidden="true">
      {sides.map(({ mode, colors: c }) => (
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
