"use client";
import { readCode, showCode } from "@core/codes";
import type { Appearance } from "@core/theme";
import {
  Copy,
  GitFork,
  SlidersHorizontal,
  X,
  Pipette,
  Search,
  Share2,
  Trash2,
} from "lucide-react";
import {
  useLayoutEffect,
  useMemo,
  useRef,
  type ReactNode,
  type RefObject,
} from "react";
import {
  colorCounts,
  colors,
  find,
  noFilters,
  sorts,
  tabs,
  type Filters,
  type Item,
} from "@/lib/explore";
import { ThemedSelect } from "./ui/select";
import { ThemeSample } from "./theme-sample";

type Own = Item & { note: string; code?: string };
type Props<T extends Item, O extends Own> = {
  items: T[];
  /** The built-in collection is still on its way. */
  loading: boolean;
  filters: Filters;
  onFilters: (filters: Filters) => void;
  /** How far down the list is, kept for coming back from a theme. */
  topRef: RefObject<number>;
  /** The row of filters is open. */
  open: boolean;
  onOpenFilters: (open: boolean) => void;
  onOpen: (item: T) => void;
  mine: O[];
  signedIn: boolean;
  onEdit: (item: O) => void;
  onShare: (item: O) => void;
  onDelete: (item: O) => void;
  onCopyCode: (item: T | O) => void;
  onRemix: (item: T) => void;
  /** Something to say above the themes, such as what a typed code opens. */
  children?: ReactNode;
};

/** A few choices of which one is on, all in view. */
function Choice<V extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: V;
  options: [value: V, label: string][];
  onChange: (value: V) => void;
}) {
  return (
    <div className="explore-choice" role="group" aria-label={label}>
      {options.map(([id, name]) => (
        <button
          key={id}
          aria-pressed={value === id}
          onClick={() => onChange(id)}
        >
          {name}
        </button>
      ))}
    </div>
  );
}

export function Explore<T extends Item, O extends Own>({
  items,
  loading,
  filters,
  onFilters,
  topRef,
  open,
  onOpenFilters,
  onOpen,
  mine,
  signedIn,
  onEdit,
  onShare,
  onDelete,
  onCopyCode,
  onRemix,
  children,
}: Props<T, O>) {
  const set = (change: Partial<Filters>) =>
    onFilters({ ...filters, ...change });
  const box = useRef<HTMLDivElement>(null);
  const shown = JSON.stringify(filters),
    last = useRef(shown);
  useLayoutEffect(() => {
    // Other themes start at the top; the same ones are where they were left.
    if (last.current !== shown) topRef.current = 0;
    last.current = shown;
    box.current!.scrollTop = topRef.current;
  }, [shown, topRef]);
  const { tab } = filters,
    isMine = tab === "mine";
  const theirs = useMemo(() => find(items, filters), [items, filters]);
  const own = isMine ? find(mine, filters) : undefined;
  const { cards, count } = own ?? theirs;
  const counts = useMemo(
    () => (open ? colorCounts(isMine ? mine : items, filters) : undefined),
    [open, isMine, mine, items, filters],
  );
  // Only the starters are here at first, and they fill these two tabs.
  const waiting =
    loading && !isMine && tab !== "classics" && tab !== "themespace";
  const typed = filters.q.trim(),
    near = /^#[0-9a-f]{6}$/i.test(typed) ? typed : filters.near;
  const cleared = { ...noFilters, tab };
  const picked = colors.find(({ id }) => id === filters.color);
  const on = [
    filters.family && {
      label: filters.family,
      off: { family: "" },
    },
    picked && {
      label: picked.label,
      swatch: picked.swatch as string,
      off: { color: "" as const },
    },
    filters.near && {
      label: filters.near,
      swatch: filters.near,
      off: { near: "" },
    },
    filters.mode && {
      label: filters.mode === "light" ? "Light" : "Dark",
      off: { mode: "" as const },
    },
  ].filter((chip) => !!chip);
  const said = waiting
    ? "Loading themes"
    : `${count} ${count === 1 ? "theme" : "themes"}${isMine ? (signedIn ? ", saved in your account" : ", saved in this browser") : ""}`;
  const filtered = shown !== JSON.stringify(cleared);

  return (
    <div
      className="explore"
      ref={box}
      onScroll={(e) => {
        topRef.current = e.currentTarget.scrollTop;
      }}
    >
      <h1 className="sr-only">Explore</h1>
      <p className="sr-only explore-status" role="status">
        {said}
      </p>
      <div className="explore-head">
        <div className="explore-tabs" role="group" aria-label="Themes to show">
          {tabs.map(({ id, label }) => (
            <button
              key={id}
              aria-pressed={tab === id}
              onClick={() => {
                box.current!.scrollTop = 0;
                set({ tab: id, family: "" });
              }}
            >
              {label}
            </button>
          ))}
        </div>
        <div className="explore-find">
          <button
            className="explore-filter-button"
            aria-expanded={open}
            aria-controls="explore-filters"
            onClick={() => onOpenFilters(!open)}
          >
            <SlidersHorizontal size={14} aria-hidden="true" />
            Filters
            {on.length > 0 && <b>{on.length}</b>}
          </button>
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
          <span className="explore-sort">
            Sort by
            <ThemedSelect
              label="Sort by"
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
                            label:
                              tab === "people" ? "Newest first" : "Best known",
                          }
                        : { ...sort },
                    )
              }
            />
          </span>
        </div>
        {open && (
          <div
            id="explore-filters"
            className="explore-filters"
            role="group"
            aria-label="Filters"
          >
            <Choice
              label="Color to match"
              value={filters.by}
              options={[
                ["background", "Background"],
                ["accent", "Accent"],
              ]}
              onChange={(by) => set({ by })}
            />
            <div className="explore-colors" role="group" aria-label="Color">
              {colors.map(({ id, label, swatch }) => (
                <button
                  key={id}
                  title={`${label} (${counts?.get(id) ?? 0})`}
                  aria-label={label}
                  aria-pressed={filters.color === id}
                  data-none={!counts?.get(id) || undefined}
                  onClick={() =>
                    set({ color: filters.color === id ? "" : id, near: "" })
                  }
                >
                  <i style={{ background: swatch }} />
                  <span>{label}</span>
                </button>
              ))}
              <label data-picked={!!near || undefined}>
                {near ? (
                  <i style={{ background: near }} />
                ) : (
                  <Pipette size={14} aria-hidden="true" />
                )}
                <span>Pick</span>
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
            <Choice
              label="Light or dark"
              value={filters.mode}
              options={[
                ["", "Both"],
                ["light", "Light"],
                ["dark", "Dark"],
              ]}
              onChange={(mode) => set({ mode })}
            />
          </div>
        )}
      </div>
      <div className="explore-results">
        <div className="explore-said">
          <span className="explore-count" aria-hidden="true">
            {said}
          </span>
          {on.map(({ label, swatch, off }) => (
            <button
              key={label}
              aria-label={`Remove filter ${label}`}
              onClick={() => set(off)}
            >
              {swatch && <i style={{ background: swatch }} />}
              {label}
              <X size={12} aria-hidden="true" />
            </button>
          ))}
          {on.length > 1 && (
            <button
              className="explore-clear"
              onClick={() =>
                onFilters({ ...cleared, q: filters.q, sort: filters.sort })
              }
            >
              Clear all
            </button>
          )}
        </div>
        {children}
        {waiting || cards.length > 0 ? (
          <div className="explore-grid">
            {waiting &&
              Array.from({ length: 15 }, (_, i) => (
                <div key={i} className="explore-card" aria-hidden="true">
                  <span className="theme-sample" />
                </div>
              ))}
            {!waiting &&
              !own &&
              theirs.cards.map(({ item, family, versions }) => (
                <article key={item.id} className="explore-card">
                  <button
                    title={`${item.theme.name}, by ${item.theme.author}`}
                    onClick={() => onOpen(item)}
                  >
                    <ThemeSample theme={item.theme} />
                    <strong>{item.theme.name}</strong>
                  </button>
                  <span className="explore-actions">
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
                    <button
                      title="Copy code"
                      aria-label={`Copy the code of ${item.theme.name}`}
                      onClick={() => onCopyCode(item)}
                    >
                      <Copy size={14} />
                    </button>
                    <button
                      title="Edit a copy in Studio"
                      aria-label={`Edit a copy of ${item.theme.name} in Studio`}
                      onClick={() => onRemix(item)}
                    >
                      <GitFork size={14} />
                    </button>
                  </span>
                </article>
              ))}
            {own &&
              own.cards.map(({ item }) => (
                <article key={item.id} className="explore-card">
                  <button
                    title={`${item.note}${item.code ? `, ${showCode(item.code)}` : ""}`}
                    aria-label={`Open ${item.theme.name} in Studio. ${item.note}`}
                    onClick={() => onEdit(item)}
                  >
                    <ThemeSample theme={item.theme} />
                    <strong>{item.theme.name}</strong>
                  </button>
                  <span className="explore-actions">
                    {item.code && (
                      <button
                        title="Copy code"
                        aria-label={`Copy the code of ${item.theme.name}`}
                        onClick={() => onCopyCode(item)}
                      >
                        <Copy size={14} />
                      </button>
                    )}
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
    </div>
  );
}
