"use client";
import { showCode } from "@core/codes";
import { shippedCode } from "@core/shipped-code";
import { readableOn, type Appearance, type Theme } from "@core/theme";
import {
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent,
} from "react";
import { nameOf, title } from "@/lib/hub-demo";
import { colorsOf, has, modes, only, ownLook, themeOf } from "@/lib/hub-themes";
import { useCopies, useCopy } from "./copies";
import { PutOn } from "./dock";
import { Star } from "./filters";
import { Icon } from "./icons";
import { Badge, Key, Segment, useRoom, Scroll } from "./parts";
import { by, Like, wearing } from "./themes";

const parts = [
  ["background", "Page"],
  ["surface", "Panel"],
  ["foreground", "Text"],
  ["muted", "Quiet"],
  ["accent", "Accent"],
  ["success", "Good"],
  ["warning", "Careful"],
  ["error", "Problem"],
];

/** One theme's own page. */
export function ThemePage({ id }: { id: string }) {
  const { hub, act, width: page, covered } = useRoom();
  const theme = themeOf(id),
    copies = useCopies(theme),
    copy = useCopy();
  const width = page - 36,
    beside = width > 720,
    across = beside ? width - 282 : width;
  const [code, setCode] = useState<string>();
  useEffect(() => {
    let on = true;
    if (theme.id !== ownLook.id)
      shippedCode(theme).then((code) => on && setCode(showCode(code)));
    return () => {
      on = false;
    };
  }, [theme]);
  const one = only(theme),
    previewing = hub.preview === id;
  const colors = modes.filter((mode) => has(theme, mode));
  const about = (
    <div className="hb-about">
      <h2>{theme.name}</h2>
      <p>
        {by(theme)}.{" "}
        {one
          ? one === "light"
            ? "Light only"
            : "Dark only"
          : "Light and dark"}
      </p>
      <PutOn theme={id} />
      <Key
        text={previewing ? "Stop previewing" : "Preview"}
        kind={previewing ? "on" : "plain"}
        onClick={() =>
          act({ do: "preview", theme: previewing ? undefined : id })
        }
      />
      <div className="hb-about-copies">
        <button
          type="button"
          className="hb-icon-button"
          aria-label={copies.code.name}
          onClick={copies.code.onClick}
        >
          <Icon of="copy" />
          {copies.link ? `Code ${code ?? ""}` : "Copy JSON"}
        </button>
        {copies.link && (
          <button
            type="button"
            className="hb-icon-button"
            aria-label={copies.link.name}
            onClick={copies.link.onClick}
          >
            <Icon of="share" />
            Copy link
          </button>
        )}
        <Star theme={theme} />
      </div>
    </div>
  );
  const wearers = (
    <div className="hb-wearers">
      {modes.map((mode) => {
        const pieces = wearing(hub, theme, mode);
        return (
          <section key={mode}>
            <h3>
              <Icon of={mode === "light" ? "sun" : "moon"} />
              Worn in {mode} mode
            </h3>
            {!pieces.length && (
              <p>
                {has(theme, mode)
                  ? "Nothing yet."
                  : `It has no ${mode} version.`}
              </p>
            )}
            {pieces.map((piece) => (
              <div key={piece.id}>
                <b>{title(piece)}</b>
                {hub.waiting[piece.id] && <small>Trying</small>}
                <span title={piece.apps.map(nameOf).join(", ")}>
                  {piece.apps.slice(0, 4).map((app) => (
                    <Badge key={app} app={app} size={17} />
                  ))}
                </span>
              </div>
            ))}
          </section>
        );
      })}
    </div>
  );
  return (
    <Scroll className="hb-theme-page">
      <div className="hb-theme-top">
        <Key
          text="All themes"
          className="hb-key hb-key-back"
          onClick={() => act({ do: "library", set: { open: undefined } })}
        >
          <Icon of="left" />
        </Key>
        <Segment
          options={["Mail", "Code"]}
          now={hub.library.code ? "Code" : "Mail"}
          pick={(kind) =>
            act({ do: "library", set: { code: kind === "Code" } })
          }
          style={{ width: 118 }}
        />
      </div>
      <div className="hb-theme-body" data-beside={beside || undefined}>
        {!beside && about}
        <div>
          <Sample theme={theme} code={hub.library.code} narrow={across < 420} />
          <h3 className="hb-colors-title">
            Colors <small>Click one to copy it</small>
          </h3>
          {colors.map((mode) => {
            const c = colorsOf(theme, mode);
            return (
              <div className="hb-colors" key={mode}>
                <Icon of={mode === "light" ? "sun" : "moon"} />
                <div>
                  {parts.map(([role, name]) => (
                    <button
                      key={role}
                      type="button"
                      style={
                        {
                          background: c[role],
                          "--ring": readableOn(c[role]),
                        } as CSSProperties
                      }
                      title={`${name}: ${c[role]}`}
                      aria-label={`Copy the ${mode} ${name.toLowerCase()} color, ${c[role]}`}
                      onClick={() => copy(c[role], `Copied ${c[role]}.`)}
                    />
                  ))}
                </div>
              </div>
            );
          })}
          {(across - 22) / 8 > 48 && (
            <div className="hb-color-names" aria-hidden="true">
              {parts.map(([role, name]) => (
                <span key={role}>{name}</span>
              ))}
            </div>
          )}
          {!beside && wearers}
        </div>
        {beside && (
          <div>
            {about}
            {wearers}
          </div>
        )}
      </div>
      <h3 className="hb-section hb-like">More like this</h3>
      <Like theme={theme} />
      <div style={{ height: 24 + covered }} />
    </Scroll>
  );
}

/** A made-up app in it, light on the left and dark on the right. */
function Sample({
  theme,
  code,
  narrow,
}: {
  theme: Theme;
  code: boolean;
  narrow: boolean;
}) {
  const [cut, setCut] = useState(50);
  const at = useRef<HTMLDivElement>(null);
  const one = only(theme),
    height = 360 + (narrow ? 50 : 0);
  if (one)
    return (
      <div className="hb-sample" style={{ height }}>
        <MadeUp theme={theme} mode={one} code={code} narrow={narrow} />
      </div>
    );
  const slide = (e: PointerEvent) => {
    const { left, width } = at.current!.getBoundingClientRect();
    setCut(Math.min(100, Math.max(0, ((e.clientX - left) / width) * 100)));
  };
  return (
    <div
      ref={at}
      className="hb-sample"
      data-cut
      style={{ height, "--cut": `${cut}%` } as CSSProperties}
      role="slider"
      tabIndex={0}
      aria-label="How much of the light version to show"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(cut)}
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        slide(e);
      }}
      onPointerMove={(e) => {
        if (e.currentTarget.hasPointerCapture(e.pointerId)) slide(e);
      }}
      onKeyDown={(e) => {
        const by = { ArrowLeft: -5, ArrowRight: 5 }[e.key];
        if (!by) return;
        e.preventDefault();
        setCut(Math.min(100, Math.max(0, cut + by)));
      }}
    >
      <MadeUp theme={theme} mode="light" code={code} narrow={narrow} />
      <MadeUp theme={theme} mode="dark" code={code} narrow={narrow} />
      <i />
      <span>
        <Icon of="sun" />
        <Icon of="moon" />
      </span>
    </div>
  );
}

const lines: [text: string, role?: string][][] = [
  [["// How long will the walk take?", "comment"]],
  [
    ["import", "keyword"],
    [" { route } "],
    ["from", "keyword"],
    [" './map.js'", "string"],
  ],
  [],
  [["function", "keyword"], [" hours", "function"], ["(km, climb) {"]],
  [["  const", "keyword"], [" pace = "], ["4.5", "number"]],
  [["  return", "keyword"], [" km / pace + climb / "], ["600", "number"]],
  [["}"]],
  [],
  [
    ["const", "keyword"],
    [" day = "],
    ["hours", "function"],
    ["(route.km, route.climb)"],
  ],
  [
    ["console."],
    ["log", "function"],
    ["("],
    ["'Home by'", "string"],
    [", "],
    ["9", "number"],
    [" + day)"],
  ],
];
/** A mail window or a code editor. */
function MadeUp({
  theme,
  mode,
  code,
  narrow,
}: {
  theme: Theme;
  mode: Appearance;
  code: boolean;
  narrow: boolean;
}) {
  const c = colorsOf(theme, mode);
  const colors = Object.fromEntries(
    Object.entries({
      page: c.background,
      panel: c.surface,
      ink: c.foreground,
      quiet: c.muted,
      accent: c.accent,
      fill: c.accentFill,
      on: c.accentForeground,
      good: c.success,
      careful: c.warning,
      problem: c.error,
      keyword: c.syntaxKeyword,
      function: c.syntaxFunction,
      string: c.syntaxString,
      number: c.syntaxNumber,
      comment: c.syntaxComment,
    }).map(([name, color]) => [`--s-${name}`, color]),
  ) as CSSProperties;
  const [rows, now] = code
    ? [["index.html", "hike.js", "map.js", "style.css"], 1]
    : [["Inbox", "Drafts", "Sent", "Archive"], 0];
  return (
    <div className="hb-made-up" data-mode={mode} style={colors}>
      <b>{code ? "hike.js" : "Mail"}</b>
      <div>
        {!narrow && (
          <ul>
            {rows.map((name, i) => (
              <li key={name} data-now={i === now || undefined}>
                {name}
              </li>
            ))}
          </ul>
        )}
        {code ? (
          <pre>
            {lines.map((line, i) => (
              <span key={i}>
                <i>{`${i + 1}`.padEnd(4)}</i>
                {line.map(([text, role], n) => (
                  <span
                    key={n}
                    style={role ? { color: `var(--s-${role})` } : undefined}
                  >
                    {text}
                  </span>
                ))}
              </span>
            ))}
          </pre>
        ) : (
          <div className="hb-mail">
            <strong>Saturday&apos;s hike</strong>
            <small>Nora Lind, 9:12</small>
            <p>
              The weather looks good until four. I put the route and the train
              times below. <em>See the map</em> if you want the short way down.
            </p>
            {[
              ["Route.pdf", "Saved", "good"],
              ["Train times", "Changed", "careful"],
              ["Photos.zip", "Too big", "problem"],
            ].map(([name, state, role]) => (
              <span
                key={name}
                style={{ "--state": `var(--s-${role})` } as CSSProperties}
              >
                {name}
                <b>{state}</b>
              </span>
            ))}
            <div>
              <b>Reply</b>
              <b>Forward</b>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
