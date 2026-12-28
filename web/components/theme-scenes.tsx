import { cssVariables, semanticVariables } from "@core/exporters";
import type { Appearance, Resolved, Theme } from "@core/theme";
import {
  Bell,
  CalendarDays,
  Check,
  ChevronDown,
  CircleAlert,
  CircleCheck,
  FileText,
  Inbox,
  Plus,
  Search,
  SendHorizontal,
  TriangleAlert,
  Users,
} from "lucide-react";
import type { CSSProperties } from "react";
import { fontVariable } from "@/lib/preferences";

type Props = { theme: Theme; mode: Appearance; colors: Resolved };

/** Puts a theme's colors, fonts and corners on a scene. */
export const sceneStyle = (theme: Theme, mode: Appearance) =>
  ({
    ...cssVariables(theme, mode),
    ...semanticVariables(theme, mode),
    "--ts-font-sans": `${fontVariable(theme.fonts.body ?? "Geist")}, system-ui, sans-serif`,
    "--ts-font-mono": `${fontVariable(theme.fonts.mono ?? "Geist Mono")}, ui-monospace, monospace`,
    "--round": `${theme.style.radius}px`,
    colorScheme: mode,
  }) as CSSProperties;

const week = [42, 65, 38, 80, 56, 92, 70];
const days = ["M", "T", "W", "T", "F", "S", "S"];

/** A planner, as an app wearing the theme would look. It fills the room it gets. */
export function OverviewScene({ theme, mode, colors: c }: Props) {
  const plans = [
    ["18:30", "Evening walk", "Riverside, with Noor", c.accent],
    ["20:00", "Dinner at Ada's", "Bring dessert", c.accent2],
    ["21:30", "Watch the comet", "Clear skies until midnight", c.accent3],
    // Only in a tall window
    ["22:45", "Night train home", "Platform 4", c.success],
    ["23:30", "Water the plants", "The fern first", c.warning],
  ];
  return (
    <div className="scene scene-planner" style={sceneStyle(theme, mode)}>
      <aside>
        <b>
          <i style={{ background: c.accentFill }} />
          Planner
        </b>
        {(
          [
            [CalendarDays, "Today", ""],
            [Inbox, "Inbox", "12"],
            [FileText, "Notes", ""],
            [Users, "People", ""],
          ] as const
        ).map(([Icon, label, count], i) => (
          <span key={label} data-on={i === 0 || undefined}>
            <Icon size={15} />
            {label}
            <small>{count}</small>
          </span>
        ))}
      </aside>
      <section>
        <header>
          <div>
            <h3>Saturday</h3>
            <p>With Noor and Ada</p>
          </div>
          <Bell size={16} />
          <span className="scene-button" data-kind="primary">
            <Plus size={14} />
            New plan
          </span>
        </header>
        <div className="scene-plans">
          {plans.map(([time, name, note, color], i) => (
            <div key={name}>
              <i style={{ background: color }} />
              <time>{time}</time>
              <div>
                <b>{name}</b>
                <p>{note}</p>
              </div>
              {i === 0 && (
                <>
                  <span className="scene-button" data-kind="primary">
                    Join
                  </span>
                  <span className="scene-button">Skip</span>
                </>
              )}
            </div>
          ))}
        </div>
        <div className="scene-pair">
          <div className="scene-card">
            <b>Steps this week</b>
            <div className="scene-bars">
              {week.map((height, i) => (
                <span key={i}>
                  <i
                    style={{
                      height: `${height}%`,
                      background: i === 5 ? c.accentFill : c.selection,
                    }}
                  />
                  {days[i]}
                </span>
              ))}
            </div>
          </div>
          <div className="scene-card scene-chat">
            <b>Noor</b>
            <div>
              <p className="scene-said">Still on for tonight?</p>
              <p className="scene-said" data-mine>
                Yes, leaving at six
              </p>
              <p className="scene-said">Meet by the bridge?</p>
              <p className="scene-said" data-mine>
                On my way
              </p>
            </div>
            <span className="scene-input">
              Message Noor
              <SendHorizontal size={14} />
            </span>
          </div>
        </div>
      </section>
    </div>
  );
}

/** The usual parts of an interface, all in view at once. */
export function ComponentsScene({ theme, mode, colors: c }: Props) {
  return (
    <div className="scene scene-parts" style={sceneStyle(theme, mode)}>
      <div className="scene-card">
        <b>Buttons</b>
        <div className="scene-row">
          <span className="scene-button" data-kind="primary">
            Save
          </span>
          <span className="scene-button">Cancel</span>
          <span className="scene-button" data-kind="danger">
            Delete
          </span>
          <span className="scene-button" data-off>
            Disabled
          </span>
        </div>
      </div>
      <div className="scene-card">
        <b>Fields</b>
        <span className="scene-input">
          Find a place
          <Search size={14} />
        </span>
        <span className="scene-input" data-focus>
          <em>Riverside</em>
          <ChevronDown size={14} />
        </span>
      </div>
      <div className="scene-card">
        <b>Choices</b>
        <div className="scene-row scene-choices">
          <span>
            <span className="scene-switch" data-on />
            Remind me
          </span>
          <span>
            <span className="scene-switch" />
            Repeat
          </span>
        </div>
        <div className="scene-row scene-choices">
          <span>
            <span className="scene-check" data-on>
              <Check size={11} strokeWidth={3} />
            </span>
            Bring water
          </span>
          <span>
            <span className="scene-check" />
            Camera
          </span>
        </div>
      </div>
      <div className="scene-card">
        <b>Tabs and tags</b>
        <div className="scene-tabset">
          <span data-on>Plans</span>
          <span>Notes</span>
          <span>People</span>
        </div>
        <div className="scene-row">
          {(
            [
              ["Done", c.success],
              ["Soon", c.warning],
              ["Late", c.error],
              ["New", c.accent],
            ] as const
          ).map(([label, color]) => (
            <span
              key={label}
              className="scene-tag"
              style={{ "--tag": color } as CSSProperties}
            >
              {label}
            </span>
          ))}
        </div>
      </div>
      <div className="scene-card">
        <b>Messages</b>
        {(
          [
            [CircleCheck, "Plan saved", c.success],
            [TriangleAlert, "Rain after nine", c.warning],
            [CircleAlert, "Couldn't reach Noor", c.error],
          ] as const
        ).map(([Icon, label, color]) => (
          <span
            key={label}
            className="scene-note"
            style={{ "--tag": color } as CSSProperties}
          >
            <Icon size={14} />
            {label}
          </span>
        ))}
      </div>
      <div className="scene-card">
        <b>List</b>
        {["Evening walk", "Dinner at Ada's", "Watch the comet"].map(
          (name, i) => (
            <span
              key={name}
              className="scene-item"
              data-on={i === 1 || undefined}
            >
              {name}
              <small>{["18:30", "20:00", "21:30"][i]}</small>
            </span>
          ),
        )}
      </div>
      <div className="scene-card">
        <b>Chart</b>
        <div className="scene-bars">
          {[1, 2, 3, 4, 5].map((n) => (
            <span key={n}>
              <i
                style={{
                  height: `${[48, 76, 60, 94, 70][n - 1]}%`,
                  background: c[`chart${n}`],
                }}
              />
            </span>
          ))}
        </div>
      </div>
      <div className="scene-card">
        <b>Progress</b>
        <span className="scene-progress">
          <i style={{ width: "68%" }} />
        </span>
        <span className="scene-slider">
          <i />
        </span>
        <p>
          68% packed. <a>See what&rsquo;s left</a>
        </p>
      </div>
    </div>
  );
}
