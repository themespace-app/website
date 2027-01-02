"use client";
import {
  baseRoles,
  codeSizeFor,
  hexPattern,
  resolveSource,
  licenses,
  type Appearance,
  type Palette,
  type Theme,
} from "@core/theme";
import {
  adjustPalette,
  deriveCounterpartMode,
  type Adjustment,
} from "@core/color-tools";
import {
  attachFonts,
  fontRoleLabels,
  fontRoles,
  packFamilies,
  type FontPack,
  type FontRole,
} from "@core/fonts";
import {
  applyPalettes,
  randomPalettes,
  type GeneratedPalettes,
  type PaletteTarget,
} from "@core/palette-tools";
import * as Menu from "@radix-ui/react-dropdown-menu";
import {
  ArrowLeft,
  ChevronDown,
  ChevronRight,
  Contrast,
  Download,
  FileJson2,
  FolderGit2,
  Globe2,
  ImagePlus,
  LoaderCircle,
  Moon,
  MoreHorizontal,
  Paintbrush,
  Redo2,
  RotateCcw,
  Shuffle,
  SlidersHorizontal,
  Sparkles,
  Sun,
  SwatchBook,
  Undo2,
  Upload,
} from "lucide-react";
import {
  useDeferredValue,
  useEffect,
  useRef,
  useState,
  type ChangeEvent,
  type ReactNode,
} from "react";
import { licenseSays, licenseUrl } from "@/lib/licenses";
import { fontVariable } from "@/lib/preferences";
import { AccessibilityReport } from "./accessibility-report";
import { Out } from "./app-setup";
import { DescribeTheme } from "./describe-theme";
import { FontPicker } from "./font-picker";
import { ImagePalettePicker } from "./image-palette-picker";
import { ThemePicker, type Shelf } from "./theme-picker";
import { ThemePreview } from "./theme-preview";
import { StageTabs, ThemeStage, sights, type Sight } from "./theme-stage";
import { Choice } from "./ui/choice";
import { ThemedSelect } from "./ui/select";

/** The colors a theme starts from, as a theme's page names them. */
const starts: Record<(typeof baseRoles)[number], string> = {
  background: "Background",
  surface: "Surface",
  accent: "Accent",
  foreground: "Text",
  muted: "Muted text",
  success: "Success",
  warning: "Warning",
  error: "Error",
};
/** Worked out from those until someone sets them. */
const groups: { name: string; roles: Record<string, string> }[] = [
  {
    name: "Buttons and accents",
    roles: {
      accentFill: "Button",
      accentForeground: "Button text",
      accent2: "Accent 2",
      accent2Foreground: "Text on accent 2",
      accent3: "Accent 3",
      accent3Foreground: "Text on accent 3",
      info: "Info",
    },
  },
  {
    name: "Surfaces",
    roles: {
      elevated: "Raised",
      input: "Field",
      border: "Border",
      hover: "Hover",
      focus: "Focus ring",
      selection: "Selection",
      selectionForeground: "Selected text",
    },
  },
  {
    name: "Code",
    roles: {
      syntaxKeyword: "Keyword",
      syntaxFunction: "Function",
      syntaxString: "String",
      syntaxNumber: "Number",
      syntaxType: "Type",
      syntaxComment: "Comment",
    },
  },
  {
    name: "Charts",
    roles: Object.fromEntries(
      [1, 2, 3, 4, 5].map((n) => [`chart${n}`, `Chart ${n}`]),
    ),
  },
  {
    name: "Terminal",
    roles: Object.fromEntries(
      [
        "Black",
        "Red",
        "Green",
        "Yellow",
        "Blue",
        "Magenta",
        "Cyan",
        "White",
      ].flatMap((name, i, all) => [
        [`ansi${i}`, name],
        [`ansi${i + all.length}`, `Bright ${name.toLowerCase()}`],
      ]),
    ),
  },
];
/** What each end of a slider does is drawn along it. */
const moves: [keyof Adjustment, string][] = [
  ["warmth", "Warmth"],
  ["hue", "Hue"],
  ["vividness", "Vividness"],
  ["brightness", "Brightness"],
  ["contrast", "Contrast"],
];
const still: Adjustment = {
  warmth: 0,
  hue: 0,
  vividness: 0,
  brightness: 0,
  contrast: 0,
};
/**
 * What an adjusted side was made from, so its sliders are where they were
 * after Undo or another tab, and moving one back gives the same colors again.
 */
const adjusted = new WeakMap<Palette, { from: Palette; by: Adjustment }>();
const adjustmentOf = (palette: Palette) =>
  adjusted.get(palette) ?? { from: palette, by: still };
const sliders = [
  ["size", "Text size", 11, 22, 1, "px"],
  ["codeSize", "Code size", 10, 18, 1, "px"],
  ["radius", "Corners", 0, 24, 1, "px"],
  ["spacing", "Spacing", 2, 8, 1, "px"],
  ["contrast", "Text contrast", 50, 200, 5, "%"],
  ["glass", "Glass", 40, 100, 5, "%"],
  ["shadow", "Shadow", 0, 1, 0.05, ""],
  ["motion", "Motion", 0, 600, 25, "ms"],
] as const;
const tabs = [
  ["colors", "Colors"],
  ["generate", "Generate"],
  ["style", "Style"],
  ["details", "Details"],
] as const;

function ColorField({
  label,
  value,
  onChange,
  onReset,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  /** Only for one that was set by hand and can be worked out again. */
  onReset?: () => void;
}) {
  const [input, setInput] = useState({ original: value, text: value });
  const text = input.original === value ? input.text : value;
  return (
    <div className="studio-color">
      <label>
        <input
          type="color"
          aria-label={`${label} color`}
          value={value}
          onChange={(e) => {
            onChange(e.target.value);
            setInput({ original: e.target.value, text: e.target.value });
          }}
        />
        <span>{label}</span>
      </label>
      {onReset && (
        <button
          className="icon-button"
          aria-label={`Reset ${label}`}
          title="Work it out from the other colors again"
          onClick={onReset}
        >
          <RotateCcw size={13} />
        </button>
      )}
      <input
        aria-label={`${label} hex`}
        spellCheck={false}
        maxLength={7}
        value={text}
        onBlur={() => setInput({ original: value, text: value })}
        onChange={(e) => {
          const next = e.target.value;
          const valid = hexPattern.test(next);
          setInput({
            original: valid ? next.toLowerCase() : value,
            text: next,
          });
          if (valid) onChange(next.toLowerCase());
        }}
      />
    </div>
  );
}

/** Choosing a family by hand makes the fonts the theme's own, not the pack's. */
function withFont(theme: Theme, role: FontRole, value?: string): Theme {
  const fonts = { ...theme.fonts };
  if (!value) delete fonts[role];
  else fonts[role] = value;
  const next = { ...theme, fonts };
  delete next.fontPack;
  return next;
}

type Props = {
  theme: Theme;
  change: (next: Theme) => void;
  /** The side being edited. */
  side: Appearance;
  onSide: (side: Appearance) => void;
  notify: (message: string) => void;
  saveState: string;
  /** The draft is still on its way, or waits for a choice. */
  waiting: boolean;
  onUndo?: () => void;
  onRedo?: () => void;
  onSave: () => void;
  onShare: () => void;
  onGet: () => void;
  onImport: (event: ChangeEvent<HTMLInputElement>) => void;
  onSource: () => void;
  onRepository: () => void;
  /** This site wears the draft already. */
  worn: boolean;
  onWear: () => void;
  onSites: () => void;
  packs: FontPack[];
  onSaveFonts: () => void;
  onFonts: () => void;
  onImage: (
    palettes: GeneratedPalettes,
    target: PaletteTarget,
    natural: Appearance | null,
  ) => void;
  /** Themes to start from. */
  shelf: Shelf;
  onStart: (item: { id: string; theme: Theme }) => void;
};
/** What has the whole column while it's open. */
type Tool = "picture" | "theme" | "words" | "advanced" | "packs";

/** The top of a tool: what it is, and the way back to the tab it's in. */
const Back = ({
  to,
  onClick,
  children,
}: {
  to: string;
  onClick: () => void;
  children: ReactNode;
}) => (
  <button
    className="studio-back"
    aria-label={`Back to ${to}`}
    onClick={onClick}
  >
    <ArrowLeft size={16} aria-hidden="true" />
    <h2>{children}</h2>
  </button>
);

/** A theme's own page, with a column to edit it in: docs/guide.md, "Studio". */
export function Studio(props: Props) {
  const { theme, side, onSide, waiting, saveState } = props;
  const [tab, setTab] = useState<(typeof tabs)[number][0]>("colors"),
    [shown, setShown] = useState("overview"),
    [sight, setSight] = useState<Sight>("normal"),
    [editing, setEditing] = useState(true),
    // What a picture or an answer would make, before it's used.
    [trial, setTrial] = useState<Theme | null>(null),
    [tool, setTool] = useState<Tool>(),
    [both, setBoth] = useState(false);
  const pickSide = (next: Appearance) => {
    setBoth(false);
    onSide(next);
  };
  // A way to start has the whole column while it's open.
  const adjusting = tab === "generate" && !tool,
    onBoth = adjusting && both && !!theme.modes.light && !!theme.modes.dark;
  const file = useRef<HTMLInputElement>(null);
  // Typing and dragging stay quick while the previews catch up.
  const drawn = useDeferredValue(trial ?? theme);
  const more = [
    { label: "Save as theme.json", Icon: FileJson2, run: props.onSource },
    {
      label: "Save as a Git repository",
      Icon: FolderGit2,
      run: props.onRepository,
    },
    {
      label: props.worn ? "This site wears it" : "Wear it on this site",
      Icon: Paintbrush,
      run: props.onWear,
      off: props.worn,
    },
    { label: "Try it on other sites", Icon: Globe2, run: props.onSites },
  ];
  return (
    <div
      className="theme-page app-page studio"
      inert={waiting}
      data-editing={editing}
    >
      <h1 className="sr-only">Studio</h1>
      <header className="theme-head">
        <div>
          <input
            className="studio-name"
            aria-label="Theme name"
            maxLength={80}
            value={theme.name}
            onChange={(e) => props.change({ ...theme, name: e.target.value })}
            onBlur={() => {
              if (!theme.name.trim())
                props.change({ ...theme, name: "My theme" });
            }}
          />
          <p className={saveState.startsWith("Not saved") ? "error-text" : ""}>
            {saveState === "Saving…" && (
              <LoaderCircle className="spin" size={12} aria-hidden="true" />
            )}
            {saveState}
            {theme.parent && ` · Remixed from ${theme.parent.name}`}
          </p>
        </div>
        <div className="theme-actions">
          <button
            className="icon-button"
            disabled={!props.onUndo}
            onClick={props.onUndo}
            aria-label="Undo"
            title="Undo (Ctrl/⌘ Z)"
          >
            <Undo2 size={16} />
          </button>
          <button
            className="icon-button"
            disabled={!props.onRedo}
            onClick={props.onRedo}
            aria-label="Redo"
            title="Redo (Ctrl/⌘ Shift Z)"
          >
            <Redo2 size={16} />
          </button>
          <button
            className="secondary-button"
            title="Keeps it in Explore, under Mine"
            onClick={props.onSave}
          >
            Save a copy
          </button>
          <button className="secondary-button" onClick={props.onShare}>
            Share
          </button>
          <button className="primary-button" onClick={props.onGet}>
            <Download size={14} />
            Get it for your apps
          </button>
          <input
            type="file"
            accept=".json,.conf,.toml,.css,.Xresources,.colorscheme,.txt,application/json,text/plain"
            aria-label="Theme file"
            hidden
            ref={file}
            onChange={props.onImport}
          />
          <Menu.Root modal={false}>
            <Menu.Trigger
              className="secondary-button"
              aria-label="More"
              title="More"
            >
              <MoreHorizontal size={16} />
            </Menu.Trigger>
            <Menu.Portal>
              <Menu.Content
                className="app-select-content theme-menu"
                align="end"
                sideOffset={6}
              >
                <Menu.Item
                  className="app-select-item"
                  onSelect={() => file.current?.click()}
                >
                  <Upload size={14} />
                  Import a theme
                </Menu.Item>
                {more.map(({ label, Icon, run, off }) => (
                  <Menu.Item
                    key={label}
                    className="app-select-item"
                    disabled={off}
                    onSelect={run}
                  >
                    <Icon size={14} />
                    {label}
                  </Menu.Item>
                ))}
              </Menu.Content>
            </Menu.Portal>
          </Menu.Root>
        </div>
      </header>
      <div className="studio-turns">
        <Choice
          label="Show"
          value={editing ? "edit" : "preview"}
          options={[
            ["edit", "Edit"],
            ["preview", "Preview"],
          ]}
          onChange={(next) => setEditing(next === "edit")}
        />
      </div>
      <div className="studio-body">
        <section className="studio-side" aria-label="Edit">
          <div className="explore-tabs" role="group" aria-label="What to edit">
            {tabs.map(([id, label]) => (
              <button
                key={id}
                aria-pressed={tab === id}
                onClick={() => {
                  setTab(id);
                  setTool(undefined);
                  setTrial(null);
                }}
              >
                {label}
              </button>
            ))}
          </div>
          <div className="studio-scroll" key={`${tab} ${tool}`}>
            {tab === "colors" ? (
              <Colors {...props} tool={tool} setTool={setTool} />
            ) : tab === "generate" ? (
              <Generate
                {...props}
                tool={tool}
                setTool={setTool}
                onTry={setTrial}
              />
            ) : tab === "style" ? (
              <Style {...props} tool={tool} setTool={setTool} />
            ) : (
              <Details {...props} />
            )}
          </div>
          {adjusting && (
            <Adjust
              {...props}
              onSide={pickSide}
              both={onBoth}
              onBoth={() => setBoth(true)}
              onTry={setTrial}
            />
          )}
        </section>
        <div className="studio-show">
          <StageTabs shown={shown} onShow={setShown}>
            <ThemedSelect
              label="See it with another sight"
              className={sight === "normal" ? "" : "is-on"}
              value={sight}
              onValueChange={(next) => setSight(next as Sight)}
              options={sights}
            />
          </StageTabs>
          <ThemeStage
            theme={drawn}
            shown={shown}
            side={onBoth ? "both" : side}
            onSide={pickSide}
            sight={sight}
          />
        </div>
      </div>
    </div>
  );
}

/** The side what's under it changes. One the theme hasn't got is made from the other. */
function Sides({
  theme,
  change,
  side,
  onSide,
  notify,
  both = false,
  onBoth,
}: Props & {
  both?: boolean;
  /** Where the two can be changed together. */
  onBoth?: () => void;
}) {
  return (
    <div className="choice studio-sides" role="group" aria-label="Side to edit">
      {(["light", "dark"] as const).map((mode) => {
        const has = !!theme.modes[mode],
          Icon = mode === "light" ? Sun : Moon;
        return (
          <button
            key={mode}
            aria-pressed={!both && side === mode}
            onClick={() => {
              if (!has) {
                change(deriveCounterpartMode(theme, side));
                notify(`Made a ${mode} side. Undo to go back.`);
              }
              onSide(mode);
            }}
          >
            <Icon size={14} aria-hidden="true" />
            {has ? "" : "Add "}
            {mode === "light"
              ? has
                ? "Light"
                : "light"
              : has
                ? "Dark"
                : "dark"}
          </button>
        );
      })}
      {onBoth && theme.modes.light && theme.modes.dark && (
        <button aria-pressed={both} onClick={onBoth}>
          <Contrast size={14} aria-hidden="true" />
          Both
        </button>
      )}
    </div>
  );
}

type Tooled = Props & { tool?: Tool; setTool: (tool?: Tool) => void };

function Colors({ tool, setTool, ...props }: Tooled) {
  const { theme, change, side, notify } = props;
  // The pickers edit colors, so they show them before contrast.
  const colors = resolveSource(theme, side) as Record<string, string>,
    palette = theme.modes[side]!;
  const put = (next: Partial<typeof palette>) =>
    change({
      ...theme,
      modes: { ...theme.modes, [side]: { ...palette, ...next } },
    });
  const override = (role: string, value?: string) => {
    const overrides = { ...palette.overrides };
    if (value) overrides[role] = value;
    else delete overrides[role];
    // The text on a button follows it.
    if (role === "accentFill") delete overrides.accentForeground;
    put({ overrides });
  };
  const set = Object.keys(palette.overrides).length;
  if (tool === "advanced")
    return (
      <div className="studio-tool">
        <Back to="Colors" onClick={() => setTool(undefined)}>
          Advanced
        </Back>
        <Sides {...props} />
        <div className="studio-note">
          <p>Made from your colors</p>
          <button
            className="text-button"
            disabled={!set}
            onClick={() => put({ overrides: {} })}
          >
            Reset all
          </button>
        </div>
        <div>
          {groups.map(({ name, roles }) => (
            <details key={name} className="studio-group">
              <summary>
                {name}
                <span aria-hidden="true">
                  {Object.keys(roles)
                    .slice(0, 8)
                    .map((role) => (
                      <i key={role} style={{ background: colors[role] }} />
                    ))}
                </span>
                <ChevronDown size={14} aria-hidden="true" />
              </summary>
              <div className="studio-colors">
                {Object.entries(roles).map(([role, label]) => (
                  <ColorField
                    key={`${side}-${role}`}
                    label={label}
                    value={colors[role]}
                    onChange={(value) => override(role, value)}
                    onReset={
                      palette.overrides[role] ? () => override(role) : undefined
                    }
                  />
                ))}
              </div>
            </details>
          ))}
        </div>
      </div>
    );
  return (
    <>
      <Sides {...props} />
      <div className="studio-colors">
        {baseRoles.map((role) => (
          <ColorField
            key={`${side}-${role}`}
            label={starts[role]}
            value={colors[role]}
            onChange={(value) => put({ [role]: value })}
          />
        ))}
      </div>
      <div className="studio-ways">
        <button onClick={() => setTool("advanced")}>
          <SlidersHorizontal size={16} aria-hidden="true" />
          <strong>Advanced</strong>
          <small>
            {set
              ? `${set} ${set === 1 ? "color" : "colors"} set by hand`
              : "Every other color, made from these"}
          </small>
          <ChevronRight size={16} aria-hidden="true" />
        </button>
      </div>
      <AccessibilityReport
        theme={theme}
        mode={side}
        onChange={(next, message) => {
          change(next);
          notify(message);
        }}
      />
    </>
  );
}

function Generate({
  tool,
  setTool,
  onTry,
  ...props
}: Props & {
  tool?: Tool;
  setTool: (tool?: Tool) => void;
  onTry: (theme: Theme | null) => void;
}) {
  const { theme, change, side, notify } = props;
  const close = () => {
    setTool(undefined);
    onTry(null);
  };
  const tryPalettes = (palettes: GeneratedPalettes, target: PaletteTarget) =>
    onTry(applyPalettes(theme, palettes, target));
  if (tool)
    return (
      <div className="studio-tool">
        <Back to="Generate" onClick={close}>
          {tool === "picture"
            ? "From a picture"
            : tool === "theme"
              ? "From a theme"
              : "From words"}
        </Back>
        {tool === "theme" ? (
          <ThemePicker
            shelf={props.shelf}
            isOn={({ id }) => theme.parent?.id === id}
            onPick={props.onStart}
          />
        ) : tool === "picture" ? (
          <ImagePalettePicker
            appearance={side}
            onTry={tryPalettes}
            onCancel={close}
            onApply={(...made) => {
              props.onImage(...made);
              close();
            }}
          />
        ) : (
          <DescribeTheme
            theme={theme}
            appearance={side}
            onTry={onTry}
            onTryPalettes={tryPalettes}
            onCancel={close}
            onApply={(next) => {
              change(next);
              close();
              notify(`${next.name} is in the Studio. Undo to go back.`);
            }}
            onPalettes={(...made) => {
              props.onImage(...made);
              close();
            }}
          />
        )}
      </div>
    );
  const ways: [string, string, typeof Shuffle, () => void][] = [
    [
      "Random",
      "New colors, light and dark",
      Shuffle,
      () => change(applyPalettes(theme, randomPalettes(), "both")),
    ],
    [
      "From a picture",
      "A photo, art or a screenshot",
      ImagePlus,
      () => setTool("picture"),
    ],
    [
      "From a theme",
      "A built-in one, a favorite or yours",
      SwatchBook,
      () => setTool("theme"),
    ],
    ["From words", "With your own AI", Sparkles, () => setTool("words")],
  ];
  return (
    <Part name="Starting point">
      <div className="studio-ways">
        {ways.map(([name, text, Icon, run]) => (
          <button key={name} onClick={run}>
            <Icon size={16} aria-hidden="true" />
            <strong>{name}</strong>
            <small>{text}</small>
          </button>
        ))}
      </div>
    </Part>
  );
}

/** Moves a side's colors together. It stays at the bottom of the column. */
function Adjust({
  both,
  onBoth,
  onTry,
  ...props
}: Props & {
  both: boolean;
  onBoth: () => void;
  onTry: (theme: Theme | null) => void;
}) {
  const { theme, change, side, notify } = props;
  const box = useRef<HTMLElement>(null),
    // A drag is shown as it goes, and is one step to undo.
    [moving, setMoving] = useState<Theme | null>(null);
  const sides = both ? (["light", "dark"] as const) : [side],
    other: Appearance = side === "dark" ? "light" : "dark";
  const { by } = adjustmentOf((moving ?? theme).modes[side]!);
  const moved = (to: Partial<Adjustment>) => {
    const from = moving ?? theme,
      modes = { ...from.modes };
    for (const mode of sides) {
      const was = adjustmentOf(modes[mode]!),
        now = { ...was.by, ...to };
      const next = adjustPalette(was.from, now);
      if (next !== was.from) adjusted.set(next, { from: was.from, by: now });
      modes[mode] = next;
    }
    return { ...from, modes };
  };
  useEffect(() => {
    if (!moving) return;
    const it = box.current!,
      settle = () => {
        change(moving);
        setMoving(null);
        onTry(null);
      };
    // The browser's own "change" is when it's let go, by any means.
    const ends = ["change", "pointerup", "pointercancel", "focusout"];
    ends.forEach((end) => it.addEventListener(end, settle));
    return () => ends.forEach((end) => it.removeEventListener(end, settle));
  }, [moving, change, onTry]);
  return (
    <section className="studio-adjust" aria-label="Adjust" ref={box}>
      <header>
        <h2>Adjust {both ? "both sides" : side}</h2>
        {/* On a phone the big preview is out of sight */}
        <ThemePreview size="tile" theme={moving ?? theme} />
        <button
          className="text-button"
          disabled={sides.every(
            (mode) => adjustmentOf(theme.modes[mode]!).by === still,
          )}
          onClick={() => change(moved(still))}
        >
          Reset
        </button>
      </header>
      <Sides {...props} both={both} onBoth={onBoth} />
      <div className="studio-sliders">
        {moves.map(([key, label]) => (
          <label key={key} data-move={key}>
            <span>{label}</span>
            <input
              aria-label={label}
              type="range"
              min={-100}
              max={100}
              value={by[key]}
              onChange={(e) => {
                const next = moved({ [key]: +e.target.value });
                setMoving(next);
                onTry(next);
              }}
            />
            <output>
              {by[key] > 0 && "+"}
              {by[key]}
            </output>
          </label>
        ))}
      </div>
      <button
        className="secondary-button"
        onClick={() => {
          change(deriveCounterpartMode(theme, side));
          notify(`Made ${other} from ${side}. Undo to go back.`);
        }}
      >
        <Contrast size={14} />
        Make {other} from {side}
      </button>
    </section>
  );
}

const Part = ({
  name,
  end,
  children,
}: {
  name: string;
  end?: ReactNode;
  children: ReactNode;
}) => (
  <section className="studio-part">
    <header>
      <h2>{name}</h2>
      {end}
    </header>
    {children}
  </section>
);

/** What someone sees of a pack before picking it: its name and text, worn. */
function PackFace({
  name,
  text,
  fonts,
}: {
  name: string;
  text: string;
  fonts: Theme["fonts"];
}) {
  const { heading, body } = packFamilies(fonts);
  const face = (family?: string) =>
    family ? { fontFamily: fontVariable(family) } : undefined;
  return (
    <>
      <b style={face(heading)}>{name}</b>
      <span style={face(body)}>{text}</span>
    </>
  );
}

function Style({
  theme,
  change,
  packs,
  onSaveFonts,
  onFonts,
  tool,
  setTool,
}: Tooled) {
  const chosen = Object.keys(theme.fonts).length > 0,
    none = "Each app keeps the fonts it has.";
  if (tool === "packs")
    return (
      <div className="studio-tool">
        <Back to="Style" onClick={() => setTool(undefined)}>
          Font packs
        </Back>
        <ul className="studio-packs">
          <li>
            <button
              className="fit-pack"
              aria-current={!chosen || undefined}
              onClick={() => change(attachFonts(theme, null))}
            >
              <PackFace name="The app’s own" text={none} fonts={{}} />
            </button>
          </li>
          {packs.map((pack) => (
            <li key={pack.id}>
              <button
                className="fit-pack"
                aria-current={theme.fontPack?.id === pack.id || undefined}
                onClick={() => change(attachFonts(theme, pack))}
              >
                <PackFace
                  name={pack.name}
                  text={pack.description || `By ${pack.author}`}
                  fonts={pack.fonts}
                />
              </button>
            </li>
          ))}
        </ul>
        <button className="secondary-button" onClick={onFonts}>
          Make your own
        </button>
      </div>
    );
  return (
    <>
      <Part
        name="Fonts"
        end={
          chosen &&
          !theme.fontPack && (
            <button className="text-button" onClick={onSaveFonts}>
              Save as a pack
            </button>
          )
        }
      >
        <div className="studio-ways studio-worn">
          <button
            aria-label={`Font pack: ${theme.fontPack?.name ?? (chosen ? "Your own mix" : "The app’s own")}`}
            onClick={() => setTool("packs")}
          >
            <PackFace
              name={
                theme.fontPack?.name ??
                (chosen ? "Your own mix" : "The app’s own")
              }
              text={
                packs.find((pack) => pack.id === theme.fontPack?.id)
                  ?.description ||
                (chosen
                  ? "Pick a pack to start over."
                  : "Pick a pack, or a font for each.")
              }
              fonts={theme.fonts}
            />
            <ChevronRight size={16} aria-hidden="true" />
          </button>
        </div>
        <div className="studio-faces">
          {fontRoles.map((role) => (
            <div key={role}>
              <FontPicker
                row
                label={fontRoleLabels[role]}
                none={
                  role === "heading" || role === "ui"
                    ? "Same as body text"
                    : "The app’s own"
                }
                category={role === "mono" ? "mono" : "all"}
                value={theme.fonts[role]}
                onValueChange={(family) =>
                  change(withFont(theme, role, family))
                }
              />
            </div>
          ))}
        </div>
      </Part>
      <Part name="Sizes and shape">
        <div className="studio-sliders">
          {sliders.map(([key, label, min, max, step, unit]) => (
            <label key={key}>
              <span>{label}</span>
              <input
                aria-label={label}
                type="range"
                min={min}
                max={max}
                step={step}
                value={theme.style[key]}
                onChange={(e) => {
                  const value = +e.target.value;
                  change({
                    ...theme,
                    style: {
                      ...theme.style,
                      // Code size follows the text size until it's set.
                      ...(key === "size" &&
                      theme.style.codeSize === codeSizeFor(theme.style.size)
                        ? { codeSize: codeSizeFor(value) }
                        : {}),
                      [key]: value,
                    },
                  });
                }}
              />
              <output>
                {key === "shadow"
                  ? `${Math.round(theme.style.shadow * 100)}%`
                  : `${theme.style[key]}${unit}`}
              </output>
            </label>
          ))}
        </div>
        <p>Apps that have no such setting keep their own.</p>
      </Part>
    </>
  );
}

function Details({ theme, change }: Props) {
  return (
    <Part name="About this theme">
      <div className="studio-fields is-tall">
        <label>
          Made by
          <input
            maxLength={80}
            value={theme.author}
            onChange={(e) => change({ ...theme, author: e.target.value })}
          />
        </label>
        <label>
          Description
          <textarea
            maxLength={500}
            rows={4}
            value={theme.description}
            onChange={(e) => change({ ...theme, description: e.target.value })}
          />
        </label>
        <label>
          License
          <ThemedSelect
            label="License"
            value={theme.license}
            onValueChange={(value) =>
              change({ ...theme, license: value as Theme["license"] })
            }
            options={[...licenses]}
          />
          <small>
            {licenseSays[theme.license]}
            {licenseUrl(theme.license) && (
              <>
                {" "}
                <Out href={licenseUrl(theme.license)!}>Read it</Out>
              </>
            )}
          </small>
        </label>
        {theme.modes.light && theme.modes.dark && (
          <label>
            Shows first
            <ThemedSelect
              label="Shows first"
              value={theme.defaultAppearance}
              onValueChange={(value) =>
                change({ ...theme, defaultAppearance: value as Appearance })
              }
              options={[
                { value: "light", label: "Light" },
                { value: "dark", label: "Dark" },
              ]}
            />
          </label>
        )}
      </div>
      {theme.parent && (
        <p>
          Remixed from {theme.parent.name} by {theme.parent.author}. That stays
          in your export.
        </p>
      )}
    </Part>
  );
}
