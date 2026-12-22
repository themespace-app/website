import { useId } from "react";
import { resolve, type Appearance } from "../../../web/lib/theme";
import { worn } from "../core/controls";
import { wireframe } from "../core/preview";
import { nearest, type Settings } from "../core/settings";

/** An app wearing the themes in use; two halves when it follows the computer. */
export function Wireframe({
  settings,
  show,
}: {
  settings: Settings;
  show: readonly Appearance[];
}) {
  const clip = useId();
  return (
    <svg className="tsp-wireframe" viewBox="0 0 100 60" aria-hidden>
      <clipPath id={clip}>
        <rect x="50" width="50" height="60" />
      </clipPath>
      {show.map((appearance, i) => (
        <g key={appearance} clipPath={i ? `url(#${clip})` : undefined}>
          {wireframe(resolve(worn(settings, appearance), nearest(settings[appearance], appearance))).map(
            ({ kind, color, radius, ...area }, at) => (
              <rect
                key={at}
                {...area}
                rx={radius}
                fill={color}
                fillOpacity={kind === "line" ? 0.25 : undefined}
                stroke={kind === "outlined" ? "#7f7f7f" : undefined}
                strokeOpacity={0.25}
                strokeWidth={0.5}
              />
            ),
          )}
        </g>
      ))}
    </svg>
  );
}
