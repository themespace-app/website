"use client";
import { readCode, showCode } from "@core/codes";
import type { Appearance, Resolved } from "@core/theme";
import {
  ChevronLeft,
  ChevronRight,
  Pipette,
  Search,
  Share2,
  Trash2,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import {
  colorCounts,
  colors,
  find,
  looks,
  noFilters,
  sorts,
  tabs,
  type Card,
  type Filters,
  type Item,
} from "@/lib/explore";
import { ThemedSelect } from "./ui/select";

/** The least room a card needs, and the space between cards. */
const least = { width: 190, height: 128, gap: 16 };
/** On a phone the cards scroll, this many at a time. */
const phone = { columns: 2, rows: 12 };

/** How many cards fit, so a page of them never needs scrolling. */
function useFit() {
  const box = useRef<HTMLDivElement>(null),
    [fit, setFit] = useState({ columns: 6, rows: 4 });
  useEffect(() => {
    const measure = () => {
      const { clientWidth: width, clientHeight: height } = box.current!;
      const room = (all: number, one: number) =>
        Math.max(2, Math.floor((all + least.gap) / (one + least.gap)));
      const next = window.matchMedia("(max-width: 760px)").matches
        ? phone
        : {
            columns: room(width, least.width),
            rows: room(height, least.height),
          };
      setFit((old) =>
        old.columns === next.columns && old.rows === next.rows ? old : next,
      );
    };
    const observer = new ResizeObserver(measure);
    observer.observe(box.current!);
    return () => observer.disconnect();
  }, []);
  return { box, fit };
}

type Own = Item & { note: string; code?: string };
type Props<T extends Item, O extends Own> = {
  items: T[];
  /** The built-in collection is still on its way. */
  loading: boolean;
  filters: Filters;
  onFilters: (filters: Filters) => void;
  /** The first card on the page. */
  from: number;
  onFrom: (from: number) => void;
  onOpen: (item: T, mode: Appearance) => void;
  mine: O[];
  signedIn: boolean;
  onEdit: (item: O) => void;
  onShare: (item: O) => void;
  onDelete: (item: O) => void;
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

export function Explore<T extends Item, O extends Own>({
  items,
  loading,
  filters,
  onFilters,
  from,
  onFrom,
  onOpen,
  mine,
  signedIn,
  onEdit,
  onShare,
  onDelete,
  children,
}: Props<T, O>) {
  const set = (change: Partial<Filters>) =>
    onFilters({ ...filters, ...change });
  const { box, fit } = useFit();
  const { tab } = filters,
    isMine = tab === "mine";
  const theirs = useMemo(() => find(items, filters), [items, filters]);
  const own = isMine ? find(mine, filters) : undefined;
  const { cards, count } = own ?? theirs;
  const counts = useMemo(
    () => colorCounts(items, filters.by),
    [items, filters.by],
  );
  // Only the starters are here at first, and they fill these two tabs.
  const waiting =
    loading && !isMine && tab !== "classics" && tab !== "themespace";
  const size = fit.columns * fit.rows,
    pages = waiting ? 1 : Math.max(1, Math.ceil(cards.length / size)),
    page = Math.min(Math.floor(from / size), pages - 1);
  const turn = (by: number) => {
    const next = page + by;
    if (next >= 0 && next < pages) onFrom(next * size);
  };
  const latest = useRef(turn);
  useEffect(() => {
    latest.current = turn;
  });
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
      if (
        (e.target as HTMLElement).closest(
          "input,textarea,select,[role=combobox],[role=listbox],[role=dialog]",
        )
      )
        return;
      if (e.key === "ArrowRight") latest.current(1);
      if (e.key === "ArrowLeft") latest.current(-1);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  const typed = filters.q.trim(),
    near = /^#[0-9a-f]{6}$/i.test(typed) ? typed : filters.near;
  const cleared = { ...noFilters, tab };
  const filtered = JSON.stringify(filters) !== JSON.stringify(cleared);
  const visible = <C,>(all: C[]) => all.slice(page * size, (page + 1) * size);

  return (
    <div className="explore">
      <h1 className="sr-only">Explore</h1>
      <div className="explore-tabs" role="group" aria-label="Themes to show">
        {tabs.map(({ id, label }) => (
          <button
            key={id}
            aria-pressed={tab === id}
            onClick={() => set({ tab: id, family: "" })}
          >
            {label}
          </button>
        ))}
      </div>
      <div className="explore-filters" role="group" aria-label="Filters">
        <label className="explore-search">
          <Search size={14} aria-hidden="true" />
          <input
            aria-label="Search themes"
            placeholder={isMine ? "Search yours" : "Name, author or code"}
            value={filters.q}
            onChange={(e) =>
              set({ q: e.target.value, tab: isMine ? "mine" : "all" })
            }
          />
        </label>
        <div className="explore-swatches" role="group" aria-label="Color">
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
            <Pipette size={13} aria-hidden="true" />
            <input
              type="color"
              aria-label="Pick any color"
              value={near || "#7c6cf0"}
              onChange={(e) => set({ near: e.target.value, color: "", q: "" })}
            />
          </label>
        </div>
        <ThemedSelect
          label="Color to match"
          value={filters.by}
          onValueChange={(by) => set({ by: by as Filters["by"] })}
          options={[
            { value: "background", label: "Match background" },
            { value: "accent", label: "Match accent" },
          ]}
        />
        <ThemedSelect
          label="Light or dark"
          value={filters.mode || "any"}
          onValueChange={(mode) =>
            set({ mode: mode === "any" ? "" : (mode as Appearance) })
          }
          options={[
            { value: "any", label: "Light & dark" },
            { value: "light", label: "Light" },
            { value: "dark", label: "Dark" },
          ]}
        />
        <ThemedSelect
          label="Order"
          value={near ? "near" : filters.sort}
          disabled={!!near}
          onValueChange={(sort) => set({ sort: sort as Filters["sort"] })}
          options={
            near
              ? [{ value: "near", label: "Closest first" }]
              : sorts.map((sort) =>
                  sort.value === "name" &&
                  (tab === "classics" || tab === "people")
                    ? {
                        value: sort.value,
                        label: tab === "people" ? "Newest first" : "Best known",
                      }
                    : { ...sort },
                )
          }
        />
        <button
          className="explore-clear"
          disabled={!filtered}
          onClick={() => onFilters(cleared)}
        >
          Clear
        </button>
        {children}
      </div>
      <div className="explore-room" ref={box}>
        {waiting || cards.length > 0 ? (
          <div
            // A new page starts at its top on a phone.
            key={`${tab} ${page}`}
            className="explore-grid"
            style={{
              gridTemplateColumns: `repeat(${fit.columns}, minmax(0, 1fr))`,
              gridTemplateRows: `repeat(${fit.rows}, minmax(0, 1fr))`,
            }}
          >
            {waiting &&
              Array.from({ length: size }, (_, i) => (
                <div key={i} className="explore-card" aria-hidden="true">
                  <span className="theme-sample" />
                </div>
              ))}
            {!waiting &&
              !own &&
              visible(theirs.cards).map(
                ({ item, mode, colors: c, family, versions }) => (
                  <article key={item.id} className="explore-card">
                    <button
                      title={`${item.theme.name}, by ${item.theme.author}`}
                      onClick={() => onOpen(item, mode)}
                    >
                      <Sample item={item} colors={c} mode={mode} />
                      <strong>{item.theme.name}</strong>
                    </button>
                    {versions > 1 && !filters.family && (
                      <button
                        className="explore-versions"
                        title={`Show all ${versions} versions of ${family}`}
                        aria-label={`Show all ${versions} versions of ${family}`}
                        onClick={() =>
                          onFilters({ ...noFilters, tab: "all", family })
                        }
                      >
                        +{versions - 1}
                      </button>
                    )}
                  </article>
                ),
              )}
            {own &&
              visible(own.cards).map(({ item, mode, colors: c }) => (
                <article key={item.id} className="explore-card">
                  <button
                    title={`${item.note}${item.code ? `, ${showCode(item.code)}` : ""}`}
                    aria-label={`Open ${item.theme.name} in Studio. ${item.note}`}
                    onClick={() => onEdit(item)}
                  >
                    <Sample item={item} colors={c} mode={mode} />
                    <strong>{item.theme.name}</strong>
                  </button>
                  <span className="explore-actions">
                    <button
                      title="Share"
                      aria-label={`Share ${item.theme.name}`}
                      onClick={() => onShare(item)}
                    >
                      <Share2 size={14} />
                    </button>
                    <button
                      title="Delete"
                      aria-label={`Delete ${item.theme.name}`}
                      onClick={() => onDelete(item)}
                    >
                      <Trash2 size={14} />
                    </button>
                  </span>
                </article>
              ))}
          </div>
        ) : (
          <div className="explore-none">
            <p>
              {isMine && !mine.length
                ? "Themes you save in the Studio show up here."
                : tab === "people" && !filtered
                  ? "Nobody has published a theme yet."
                  : readCode(typed)
                    ? "No theme is called that, but it could be a code."
                    : "Nothing here fits that."}
            </p>
            {!isMine && tab !== "all" && filtered && (
              <button
                className="text-button"
                onClick={() => set({ tab: "all" })}
              >
                Look in All
              </button>
            )}
          </div>
        )}
      </div>
      <div className="explore-foot">
        <span role="status">
          {waiting
            ? "Loading themes"
            : `${count} ${count === 1 ? "theme" : "themes"}`}
          {filters.family && ` in ${filters.family}`}
          {near && `, closest to ${near} first`}
          {isMine &&
            (signedIn ? ", saved in your account" : ", saved in this browser")}
        </span>
        <div role="group" aria-label="Pages">
          <button
            aria-label="Previous page"
            disabled={page === 0}
            onClick={() => turn(-1)}
          >
            <ChevronLeft size={16} />
          </button>
          <span>
            {page + 1} / {pages}
          </span>
          <button
            aria-label="Next page"
            disabled={page === pages - 1}
            onClick={() => turn(1)}
          >
            <ChevronRight size={16} />
          </button>
        </div>
        <a
          href="https://github.com/tinted-theming/schemes"
          target="_blank"
          rel="noopener noreferrer"
        >
          With Tinted Theming&rsquo;s collection (MIT)
        </a>
      </div>
    </div>
  );
}
