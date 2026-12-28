"use client";
import { showCode } from "@core/codes";
import type { Appearance, Resolved } from "@core/theme";
import {
  ArrowRight,
  Moon,
  Pipette,
  Plus,
  Search,
  Share2,
  Sun,
  Trash2,
} from "lucide-react";
import { useMemo, type ReactNode } from "react";
import {
  colorCounts,
  colors,
  find,
  kinds,
  looks,
  noFilters,
  sorts,
  type Card,
  type Filters,
  type Item,
  type KindId,
} from "@/lib/explore";
import { ThemedSelect } from "./ui/select";

const tabs = [
  { id: "discover", label: "Discover" },
  { id: "all", label: "All" },
  { id: "mine", label: "Mine" },
] as const;
const modes = [
  { id: "", label: "Any" },
  { id: "light", label: "Light" },
  { id: "dark", label: "Dark" },
] as const;
const shelves: KindId[] = [
  "people",
  "themespace",
  "vivid",
  "muted",
  "high-contrast",
  "low-contrast",
];
/** How many themes a shelf shows, and All adds at a time. */
const shelf = 4;
export const pageSize = 24;

type Own = Item & { note: string; code?: string };
type Props<T extends Item, O extends Own> = {
  items: T[];
  /** The built-in collection is still on its way. */
  loading: boolean;
  filters: Filters;
  onFilters: (filters: Filters) => void;
  shown: number;
  onShown: (shown: number) => void;
  onOpen: (item: T, mode: Appearance) => void;
  mine: O[];
  signedIn: boolean;
  onEdit: (item: O) => void;
  onShare: (item: O) => void;
  onDelete: (item: O) => void;
  onCreate: () => void;
  /** Something to say above the themes, such as what a typed code opens. */
  children?: ReactNode;
};

/** A few lines of code in a theme's colors, with its other side beside them. */
function Sample({
  item,
  colors: c,
  mode,
}: Pick<Card<Item>, "item" | "colors" | "mode">) {
  const other = looks(item.theme).find((look) => look.mode !== mode);
  return (
    <span
      className="theme-sample"
      style={{ background: c.background, color: c.foreground }}
      aria-hidden="true"
    >
      <span>
        <code>
          <i style={{ color: c.syntaxComment }}>{"// tonight"}</i>
          {"\n"}
          <i style={{ color: c.syntaxKeyword }}>const</i> sky ={" "}
          <i style={{ color: c.syntaxString }}>&quot;dusk&quot;</i>
          {"\n"}
          <i style={{ color: c.syntaxFunction }}>paint</i>(sky,{" "}
          <i style={{ color: c.syntaxNumber }}>24</i>)
        </code>
        <Dots colors={c} />
      </span>
      {other && (
        <span style={{ background: other.colors.background }}>
          <Dots colors={other.colors} />
        </span>
      )}
    </span>
  );
}
const Dots = ({ colors: c }: { colors: Resolved }) => (
  <span className="theme-dots">
    {[c.accentFill, c.error, c.warning, c.success].map((color, i) => (
      <i key={i} style={{ background: color }} />
    ))}
  </span>
);

function Skeletons({ count }: { count: number }) {
  return Array.from({ length: count }, (_, i) => (
    <div key={i} className="explore-card explore-waiting" aria-hidden="true">
      <span className="theme-sample" />
    </div>
  ));
}

export function Explore<T extends Item, O extends Own>({
  items,
  loading,
  filters,
  onFilters,
  shown,
  onShown,
  onOpen,
  mine,
  signedIn,
  onEdit,
  onShare,
  onDelete,
  onCreate,
  children,
}: Props<T, O>) {
  const set = (change: Partial<Filters>) =>
    onFilters({ ...filters, ...change });
  const { cards, count } = useMemo(
    () => find(items, filters),
    [items, filters],
  );
  const counts = useMemo(
    () => colorCounts(items, filters.by),
    [items, filters.by],
  );
  const picks = useMemo(() => {
    if (loading) return [];
    // No theme is on two shelves.
    const seen = new Set<string>();
    return shelves.map((kind) => {
      const found = find(items, {
        ...noFilters,
        kind,
        // Spread over the colors, so a shelf never shows four alike.
        sort: kind === "people" ? "name" : "color",
      });
      const fresh = found.cards.filter(({ item }) => !seen.has(item.id));
      const step = kind === "people" ? 1 : Math.max(1, fresh.length / shelf);
      const cards = Array.from(
        { length: Math.min(shelf, fresh.length) },
        (_, i) => fresh[Math.floor(i * step)],
      );
      for (const { item } of cards) seen.add(item.id);
      return { kind, count: found.count, cards };
    });
  }, [items, loading]);
  const known = useMemo(
    () => find(items, { ...noFilters, kind: "classics" }),
    [items],
  );
  const near = /^#[0-9a-f]{6}$/i.test(filters.q.trim())
    ? filters.q.trim()
    : filters.near;
  const cleared = { ...noFilters, tab: filters.tab };
  const filtered = JSON.stringify(filters) !== JSON.stringify(cleared);
  const own = mine.filter((item) =>
    item.theme.name.toLowerCase().includes(filters.q.trim().toLowerCase()),
  );

  const card = ({ item, mode, colors: c, family, versions }: Card<T>) => (
    <article key={item.id} className="explore-card">
      <button onClick={() => onOpen(item, mode)}>
        <Sample item={item} colors={c} mode={mode} />
        <strong>{item.theme.name}</strong>
        <small>
          {item.theme.author === "Unknown"
            ? "Unknown author"
            : item.theme.author}
        </small>
      </button>
      {versions > 1 && !filters.family && (
        <button
          className="explore-versions"
          aria-label={`Show all ${versions} versions of ${family}`}
          onClick={() => onFilters({ ...noFilters, tab: "all", family })}
        >
          {versions} versions
        </button>
      )}
    </article>
  );

  return (
    <div className="page-column explore">
      <div className="page-title">
        <h1>Explore</h1>
        <button className="secondary-button" onClick={onCreate}>
          <Plus size={16} />
          Create a theme
        </button>
      </div>
      <div className="explore-top">
        <div className="segments" role="group" aria-label="Themes to show">
          {tabs.map(({ id, label }) => (
            <button
              key={id}
              aria-pressed={filters.tab === id}
              onClick={() => onFilters({ ...noFilters, tab: id })}
            >
              {label}
              {id === "mine" && mine.length > 0 && <small>{mine.length}</small>}
            </button>
          ))}
        </div>
        <div className="search-field">
          <Search size={16} />
          <input
            aria-label="Search themes"
            placeholder={
              filters.tab === "mine"
                ? "Search your themes"
                : "Name, author, #color or code"
            }
            value={filters.q}
            onChange={(e) =>
              set({
                q: e.target.value,
                tab: filters.tab === "mine" ? "mine" : "all",
              })
            }
          />
        </div>
      </div>

      {filters.tab === "discover" && (
        <>
          {children}
          <section>
            <div className="explore-head">
              <h2>Classics</h2>
              <button
                className="text-button"
                aria-label={`See all ${known.count} classics`}
                onClick={() => set({ tab: "all", kind: "classics" })}
              >
                See all {known.count} <ArrowRight size={14} />
              </button>
            </div>
            <div className="explore-grid">
              {known.cards.slice(0, shelf * 2).map(card)}
            </div>
          </section>
          <section>
            <div className="explore-head">
              <h2>By background color</h2>
            </div>
            <div className="explore-colors">
              {colors.map((color) => (
                <button
                  key={color.id}
                  onClick={() => set({ tab: "all", color: color.id })}
                >
                  <i style={{ background: color.swatch }} />
                  <span>{color.label}</span>
                  <small>{loading ? "\u00a0" : counts.get(color.id)}</small>
                </button>
              ))}
            </div>
          </section>
          {loading ? (
            <section>
              <div className="explore-grid">
                <Skeletons count={shelf * 2} />
              </div>
            </section>
          ) : (
            picks
              .filter((pick) => pick.count)
              .map((pick) => {
                const { label } = kinds.find((k) => k.id === pick.kind)!;
                return (
                  <section key={pick.kind}>
                    <div className="explore-head">
                      <h2>{label}</h2>
                      <button
                        className="text-button"
                        aria-label={`See all ${pick.count}: ${label}`}
                        onClick={() => set({ tab: "all", kind: pick.kind })}
                      >
                        See all {pick.count} <ArrowRight size={14} />
                      </button>
                    </div>
                    <div className="explore-grid explore-shelf">
                      {pick.cards.map(card)}
                    </div>
                  </section>
                );
              })
          )}
        </>
      )}

      {filters.tab === "all" && (
        <>
          <div className="explore-filters">
            <div>
              <div
                className="segments"
                role="group"
                aria-label="Color to match"
              >
                {(["background", "accent"] as const).map((by) => (
                  <button
                    key={by}
                    aria-pressed={filters.by === by}
                    onClick={() => set({ by })}
                  >
                    {by === "background" ? "Background" : "Accent"}
                  </button>
                ))}
              </div>
              <div
                className="explore-swatches"
                role="group"
                aria-label={`${filters.by === "accent" ? "Accent" : "Background"} color`}
              >
                {colors.map((color) => (
                  <button
                    key={color.id}
                    title={`${color.label} (${counts.get(color.id) ?? 0})`}
                    aria-label={color.label}
                    aria-pressed={filters.color === color.id}
                    onClick={() =>
                      set({
                        color: filters.color === color.id ? "" : color.id,
                        near: "",
                      })
                    }
                  >
                    <i style={{ background: color.swatch }} />
                  </button>
                ))}
                <label
                  title="Pick any color"
                  data-picked={!!near || undefined}
                  style={near ? { background: near } : undefined}
                >
                  <Pipette size={15} aria-hidden="true" />
                  <input
                    type="color"
                    aria-label="Pick any color"
                    value={near || "#7c6cf0"}
                    onChange={(e) =>
                      set({ near: e.target.value, color: "", q: "" })
                    }
                  />
                </label>
              </div>
              <div className="segments" role="group" aria-label="Light or dark">
                {modes.map(({ id, label }) => (
                  <button
                    key={id}
                    aria-pressed={filters.mode === id}
                    onClick={() => set({ mode: id })}
                  >
                    {id === "light" && <Sun size={14} aria-hidden="true" />}
                    {id === "dark" && <Moon size={14} aria-hidden="true" />}
                    {label}
                  </button>
                ))}
              </div>
            </div>
            <div>
              <div className="explore-kinds" role="group" aria-label="Kind">
                {kinds.map(({ id, label }) => (
                  <button
                    key={id}
                    aria-pressed={filters.kind === id}
                    onClick={() => set({ kind: filters.kind === id ? "" : id })}
                  >
                    {label}
                  </button>
                ))}
              </div>
              <ThemedSelect
                label="Order"
                value={near ? "near" : filters.sort}
                disabled={!!near}
                onValueChange={(sort) => set({ sort: sort as Filters["sort"] })}
                options={
                  near
                    ? [{ value: "near", label: "Closest first" }]
                    : sorts.map((sort) => ({ ...sort }))
                }
              />
            </div>
          </div>
          <div className="explore-count">
            <span role="status">
              {loading ? "Loading themes" : `${count} themes`}
              {filters.family && ` in ${filters.family}`}
              {near && `, closest to ${near} first`}
            </span>
            <button
              className="text-button"
              disabled={!filtered}
              onClick={() => onFilters(cleared)}
            >
              Clear
            </button>
            {children}
          </div>
          <div className="explore-grid">
            {loading ? (
              <Skeletons count={shelf * 3} />
            ) : (
              cards.slice(0, shown).map(card)
            )}
          </div>
          {!loading && cards.length > shown && (
            <button
              className="secondary-button explore-more"
              onClick={() => onShown(shown + pageSize)}
            >
              Show more
            </button>
          )}
          {!loading && !cards.length && (
            <p className="explore-none">
              {filters.kind === "people" && count === 0
                ? "Nobody has published a theme like this yet."
                : "No theme fits all of that."}
            </p>
          )}
        </>
      )}

      {filters.tab === "mine" && (
        <>
          <div className="explore-count">
            <span>
              {signedIn ? "Saved in your account" : "Saved in this browser"}
            </span>
          </div>
          {own.length > 0 ? (
            <div className="explore-grid">
              {own.map((item) => {
                const [look] = looks(item.theme);
                return (
                  <article key={item.id} className="explore-card">
                    <button
                      aria-label={`Open ${item.theme.name} in Studio`}
                      onClick={() => onEdit(item)}
                    >
                      <Sample
                        item={item}
                        colors={look.colors}
                        mode={look.mode}
                      />
                      <strong>{item.theme.name}</strong>
                      <small>
                        {item.note}
                        {item.code && (
                          <>
                            {" "}
                            <span className="theme-code">
                              {showCode(item.code)}
                            </span>
                          </>
                        )}
                      </small>
                    </button>
                    <span className="explore-actions">
                      <button
                        className="icon-button"
                        title="Share"
                        aria-label={`Share ${item.theme.name}`}
                        onClick={() => onShare(item)}
                      >
                        <Share2 size={15} />
                      </button>
                      <button
                        className="icon-button"
                        title="Delete"
                        aria-label={`Delete ${item.theme.name}`}
                        onClick={() => onDelete(item)}
                      >
                        <Trash2 size={15} />
                      </button>
                    </span>
                  </article>
                );
              })}
            </div>
          ) : (
            <p className="explore-none">
              {mine.length
                ? "None of your themes is called that."
                : "Themes you save in the Studio show up here."}
            </p>
          )}
        </>
      )}
      {filters.tab !== "mine" && (
        <p className="explore-credit">
          Includes the{" "}
          <a
            href="https://github.com/tinted-theming/schemes"
            target="_blank"
            rel="noopener noreferrer"
          >
            Tinted Theming
          </a>{" "}
          collection (MIT), each theme credited to its author.
        </p>
      )}
    </div>
  );
}
