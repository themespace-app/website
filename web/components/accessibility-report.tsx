"use client";
import { useMemo, useState } from "react";
import {
  auditColorBlind,
  auditContrast,
  fixContrast,
  makeAccessible,
  visions,
  type Level,
} from "@core/accessibility";
import type { Appearance, Theme } from "@core/theme";
import { Choice } from "./ui/choice";

/** Who can read this theme, and one step to let everyone. */
export function AccessibilityReport({
  theme,
  mode,
  onChange,
}: {
  theme: Theme;
  mode: Appearance;
  onChange: (next: Theme, message: string) => void;
}) {
  const [level, setLevel] = useState<Level>("AA"),
    [all, setAll] = useState(false);
  const checks = useMemo(
      () => auditContrast(theme, mode, level),
      [theme, mode, level],
    ),
    confused = useMemo(() => auditColorBlind(theme, mode), [theme, mode]);
  const failing = checks.filter((check) => !check.pass);
  const shown = all ? checks : failing;
  const seen = [...new Set(confused.map((c) => c.vision))].map((vision) => ({
    vision,
    pairs: confused
      .filter((c) => c.vision === vision)
      .map((c) => `${c.a} and ${c.b}`)
      .join(", "),
  }));
  const fix = (label: string, run: () => void) => (
    <button
      type="button"
      className="secondary-button"
      aria-label={label}
      onClick={run}
    >
      Fix
    </button>
  );
  return (
    <section className="readable" aria-label="Readability">
      <header>
        <h2>Readability</h2>
        <Choice
          label="Standard"
          value={level}
          options={[
            ["AA", "AA"],
            ["AAA", "AAA"],
          ]}
          onChange={setLevel}
        />
      </header>
      <div>
        <p role="status">
          {failing.length
            ? `${failing.length} of ${checks.length} hard to read`
            : `All ${checks.length} can be read`}
        </p>
        {failing.length > 0 &&
          fix("Fix what's hard to read", () =>
            onChange(
              fixContrast(theme, mode, level),
              `Every ${mode} color reads at ${level} now. Undo brings the old ones back.`,
            ),
          )}
      </div>
      {shown.length > 0 && (
        <ul>
          {shown.map((check) => (
            <li
              key={check.id}
              title={`${check.ratio.toFixed(2)}:1, needs ${check.target}:1`}
            >
              <span style={{ background: check.bg, color: check.fg }}>Aa</span>
              {check.label}
              <b data-pass={check.pass}>{check.ratio.toFixed(1)}</b>
            </li>
          ))}
        </ul>
      )}
      <button
        type="button"
        className="text-button"
        aria-expanded={all}
        onClick={() => setAll(!all)}
      >
        {all ? "Show problems only" : "Show every check"}
      </button>
      <div>
        <p role="status">
          {confused.length
            ? "Some status colors look alike to color-blind people"
            : "Color-blind people can tell status colors apart"}
          {seen.map(({ vision, pairs }) => (
            <small key={vision}>
              {visions[vision].label}: {pairs}
            </small>
          ))}
        </p>
        {confused.length > 0 &&
          fix("Fix the ones that look alike", () =>
            onChange(
              makeAccessible(theme, mode, level),
              "Success, warning, and error are easy to tell apart now.",
            ),
          )}
      </div>
    </section>
  );
}
