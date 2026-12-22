import { useId, type CSSProperties } from "react";
import { change, controls, valueOf } from "../core/controls";
import { appearances, type Settings } from "../core/settings";
import { Right } from "./icons";
import { Wireframe } from "./pictures";
import { useThemeSpace } from "./provider";

type Change = { onChange: (next: Settings) => void };
const tiles = [
  { mode: "system", label: "System", show: appearances },
  { mode: "light", label: "Light", show: ["light"] },
  { mode: "dark", label: "Dark", show: ["dark"] },
] as const;

/** System, light and dark, each a picture of the themes chosen for it. */
export function Modes({ settings, onChange }: Change & { settings: Settings }) {
  const id = useId();
  return (
    <fieldset className="tsp-section">
      <legend>Color scheme</legend>
      <div className="tsp-tiles">
        {tiles.map(({ mode, label, show }) => (
          <label key={mode} className="tsp-tile">
            <input
              type="radio"
              name={id}
              checked={settings.mode === mode}
              onChange={() => onChange({ ...settings, mode })}
            />
            <Wireframe settings={settings} show={show} />
            {label}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

/** The sliders, behind a row that opens them. */
export function Sliders({ onChange }: Change) {
  const { settings, appearance } = useThemeSpace();
  const id = useId();
  return (
    <details className="tsp-interface">
      <summary>
        <span>
          <strong>Interface</strong>
          <span className="tsp-quiet">Text size, contrast, menus and corners</span>
        </span>
        <Right />
      </summary>
      {controls.map((control) => {
        const { key, label, hint, unit, min, max, step } = control;
        const value = valueOf(control, settings, appearance);
        return (
          <div key={key} className="tsp-slider">
            <div>
              <label htmlFor={id + key}>{label}</label>
              <p id={`${id}${key}-hint`} className="tsp-quiet">
                {hint}
              </p>
            </div>
            {settings.changes[key] !== undefined && (
              <button
                type="button"
                className="tsp-reset"
                title="Go back to what the theme says"
                aria-label={`Reset ${label.toLowerCase()}`}
                onClick={() => onChange(change(settings, control, undefined))}
              >
                Reset
              </button>
            )}
            <input
              id={id + key}
              type="range"
              {...{ min, max, step, value }}
              aria-describedby={`${id}${key}-hint`}
              aria-valuetext={value + unit}
              style={{ "--tsp-fill": `${((value - min) / (max - min)) * 100}%` } as CSSProperties}
              onChange={(event) =>
                onChange(change(settings, control, event.target.valueAsNumber))
              }
            />
            <output htmlFor={id + key}>{value + unit}</output>
          </div>
        );
      })}
    </details>
  );
}
