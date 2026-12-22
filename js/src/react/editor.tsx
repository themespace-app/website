import { useState } from "react";
import { extractImagePalette, IMAGE_PALETTE_ACCEPT } from "../../../web/lib/image-palette";
import { hexPattern } from "../../../web/lib/theme";
import {
  groups,
  roles,
  saveDraft,
  setShade,
  shadeIn,
  tryOn,
  useImage as takeColors,
  type Shade,
} from "../core/draft";
import { appearances, has } from "../core/settings";
import { DropBox } from "./browser";
import { Create, Picture } from "./icons";
import { Said } from "./panel";
import { useBeforePaint, useSession, useStore, type Editing } from "./provider";

/** Dresses the app in the theme that's being made, for as long as this is shown. */
export function useWearing({ draft, appearance }: Editing) {
  const store = useStore();
  useBeforePaint(
    () => store.wearInstead((settings) => tryOn(settings, draft, appearance)),
    [store, draft, appearance],
  );
  useBeforePaint(() => () => store.wearInstead(undefined), [store]);
}

export const titleOf = ({ draft }: Editing) => (draft.isEdit ? "Edit theme" : "Create theme");

/** Keeps the theme, or says why it can't. */
export function useSaving({ draft }: Editing) {
  const store = useStore(),
    { say, stop } = useSession();
  return (event: { preventDefault: () => void; currentTarget: HTMLFormElement }) => {
    event.preventDefault();
    try {
      const saved = saveDraft(store.get(), draft, store.catalog);
      store.set(saved.settings);
      stop();
      say({ text: `Saved ${saved.theme.name}.` });
    } catch (error) {
      say({ text: (error as Error).message, problem: true });
      if (!draft.name.trim())
        event.currentTarget.querySelector<HTMLInputElement>("[data-tsp-named]")?.focus();
    }
  };
}

/** The editor in the panel's place, for an app without windows over it. */
export function InlineEditor({ editing }: { editing: Editing }) {
  useWearing(editing);
  const save = useSaving(editing);
  return (
    <form className="tsp-page" onSubmit={save}>
      <h3 tabIndex={-1} data-tsp-start>
        {titleOf(editing)}
      </h3>
      <Details editing={editing} />
      <Colors editing={editing} />
      <SaveLine editing={editing} />
    </form>
  );
}

/** What the theme is called, which half is shown, and starting from an image. */
export function Details({ editing: { draft, appearance } }: { editing: Editing }) {
  const { message, say, change } = useSession();
  const [busy, setBusy] = useState(false);
  const halves = appearances.filter((a) => has(draft.theme, a));
  async function read(file: File) {
    say(undefined);
    setBusy(true);
    try {
      const { colors } = await extractImagePalette(file);
      // A theme from a picture has both halves.
      change((now) => ({ draft: takeColors(now.draft, colors) }));
    } catch (error) {
      say({ text: (error as Error).message, problem: true });
    }
    setBusy(false);
  }
  return (
    <div className="tsp-details">
      <Said />
      <label className="tsp-line">
        Name
        <input
          className="tsp-input"
          data-tsp-named
          value={draft.name}
          maxLength={80}
          aria-invalid={!!message?.problem && !draft.name.trim()}
          onChange={(event) => {
            const name = event.target.value;
            change((now) => ({ draft: { ...now.draft, name } }));
            say(undefined);
          }}
        />
      </label>
      <div className="tsp-line">
        Appearance
        <div className="tsp-tabs" role="group" aria-label="Which colors to edit">
          {/* A theme with one half has nothing to switch to. */}
          {halves.map((half) => (
            <button
              key={half}
              type="button"
              aria-label={half === "light" ? "Light colors" : "Dark colors"}
              aria-pressed={appearance === half}
              onClick={() => change(() => ({ appearance: half }))}
            >
              {half === "light" ? "Light" : "Dark"}
            </button>
          ))}
        </div>
      </div>
      <DropBox
        title="From an image"
        hint="It stays on this computer"
        accept={IMAGE_PALETTE_ACCEPT}
        disabled={busy}
        onFile={(file) => void read(file)}
        action={
          <>
            <Picture />
            {busy ? "Reading it…" : "Choose image"}
          </>
        }
      />
    </div>
  );
}

/** Showing where the app uses a colour, where that's possible. */
type Finding = { selected?: Shade; onSelect: (shade: Shade) => void };

export function Colors({
  editing: { draft, appearance, advanced },
  finding,
}: {
  editing: Editing;
  finding?: Finding;
}) {
  const { change } = useSession();
  const all = groups.flatMap((group) => group.shades);
  const row = (shade: Shade) => {
    const color = shadeIn(draft, shade, appearance);
    const set = (next: string) =>
      change((now) => ({ draft: setShade(now.draft, shade, now.appearance, next) }));
    const selected = finding?.selected?.name === shade.name;
    return (
      <div key={shade.name} className="tsp-line tsp-color" data-shade={shade.name} data-selected={selected || undefined}>
        {finding ? (
          <button
            type="button"
            aria-pressed={selected}
            title={selected ? "Stop showing" : "Show where it's used"}
            onClick={() => finding.onSelect(shade)}
          >
            {shade.label}
          </button>
        ) : (
          <span>{shade.label}</span>
        )}
        <HexInput label={`${shade.label} code`} value={color} onChange={set} />
        <input
          type="color"
          aria-label={`${shade.label} color`}
          value={color}
          onChange={(event) => set(event.target.value)}
        />
      </div>
    );
  };
  return (
    <div className="tsp-colors">
      <div className="tsp-line">
        <h4>Colors</h4>
        <label className="tsp-switch">
          <input
            type="checkbox"
            role="switch"
            checked={advanced}
            onChange={(event) => {
              const on = event.target.checked;
              change(() => ({ advanced: on }));
            }}
          />
          Advanced
        </label>
      </div>
      <div className="tsp-shades">
        {advanced
          ? groups.map((group) => (
              <section key={group.title} aria-label={group.title}>
                <h4>{group.title}</h4>
                {group.shades.map(row)}
              </section>
            ))
          : roles.map((role) => row(all.find((shade) => shade.name === role.key)!))}
      </div>
    </div>
  );
}

export function SaveLine({ editing }: { editing: Editing }) {
  const { say, stop } = useSession();
  return (
    <div className="tsp-row tsp-end">
      <button
        type="button"
        className="tsp-button"
        onClick={() => {
          say(undefined);
          stop();
        }}
      >
        Cancel
      </button>
      <button className="tsp-button tsp-primary">
        <Create />
        {editing.draft.isEdit ? "Save changes" : "Save theme"}
      </button>
    </div>
  );
}

/** Takes a colour once it's complete; leaving it half typed puts the old one back. */
function HexInput({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  const [typed, setTyped] = useState<string>();
  return (
    <input
      className="tsp-input tsp-hex"
      aria-label={label}
      value={typed ?? value}
      maxLength={7}
      spellCheck={false}
      autoComplete="off"
      onChange={(event) => {
        const text = event.target.value.trim();
        setTyped(text);
        const color = text.startsWith("#") ? text : `#${text}`;
        if (hexPattern.test(color)) onChange(color);
      }}
      onBlur={() => setTyped(undefined)}
    />
  );
}

/** A bit of an app, for when the editor covers the real one. It wears the theme too. */
export function Sample() {
  const code: [text: string, kind?: string][] = [
    ["// how long a note takes to read\n", "comment"],
    ["let ", "keyword"],
    ["minutes"],
    [": ", "quiet"],
    ["u32", "type"],
    [" = ", "quiet"],
    ["read", "function"],
    ["(", "quiet"],
    ['"today"', "string"],
    [", ", "quiet"],
    ["200", "number"],
    [");", "quiet"],
  ];
  return (
    <section className="tsp-sample" aria-label="Sample">
      <h4>Sample</h4>
      <div>
        <strong>Weekly notes</strong>
        <p>Text people read, on a panel.</p>
        <p className="tsp-quiet">Quiet text, for what matters less.</p>
        <div className="tsp-row">
          <span className="tsp-button tsp-primary">New note</span>
          <span className="tsp-button">Share</span>
          <span style={{ color: "var(--ts-accent)" }}>A link</span>
        </div>
        <span className="tsp-sample-field">A text field</span>
        <div className="tsp-row tsp-states">
          {["Success", "Warning", "Error", "Info"].map((name) => (
            <span key={name}>
              <i style={{ background: `var(--ts-${name.toLowerCase()})` }} />
              {name}
            </span>
          ))}
        </div>
        <pre>
          {code.map(([text, kind], i) => (
            <span
              key={i}
              style={{
                color: `var(--ts-${!kind ? "foreground" : kind === "quiet" ? "muted" : `syntax-${kind}`})`,
              }}
            >
              {text}
            </span>
          ))}
        </pre>
      </div>
    </section>
  );
}
