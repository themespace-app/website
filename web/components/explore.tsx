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
import * as Popover from "@radix-ui/react-popover";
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
  onOpen: (item: T, mode: Appearance) => void;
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

export function Explore<T extends Item, O extends Own>({
  items,
  loading,
  filters,
  onFilters,
  topRef,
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
    () => colorCounts(items, filters.by),
    [items, filters.by],
  );
  // Only the starters are here at first, and they fill these two tabs.
  const waiting =
    loading && !isMine && tab !== "classics" && tab !== "themespace";
  const typed = filters.q.trim(),
    near = /^#[0-9a-f]{6}$/i.test(typed) ? typed : filters.near;
  const cleared = { ...noFilters, tab };
  const on = [
    filters.color || filters.near,
    filters.by !== noFilters.by,
    filters.mode,
    filters.sort !== noFilters.sort,
    filters.family,
  ].filter(Boolean).length;
  const said = waiting
    ? "Loading themes"
    : `${count} ${count === 1 ? "theme" : "themes"}${filters.family && ` in ${filters.family}`}${isMine ? (signedIn ? ", saved in your account" : ", saved in this browser") : ""}`;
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
      <p className="sr-only explore-count" role="status">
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
          {on > 0 && (
            <button
              className="explore-clear"
              aria-label="Clear filters"
              title="Clear filters"
              onClick={() => onFilters({ ...cleared, q: filters.q })}
            >
              <X size={14} />
            </button>
          )}
          <Popover.Root>
            <Popover.Trigger className="explore-filter-button">
              <SlidersHorizontal size={14} aria-hidden="true" />
              Filters
              {on > 0 && <b>{on}</b>}
            </Popover.Trigger>
            <Popover.Portal>
              <Popover.Content
                className="explore-filters"
                aria-label="Filters"
                align="end"
                sideOffset={6}
                collisionPadding={12}
              >
                <div
                  className="explore-swatches"
                  role="group"
                  aria-label="Color"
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
                    <Pipette size={13} aria-hidden="true" />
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
                  onValueChange={(sort) =>
                    set({ sort: sort as Filters["sort"] })
                  }
                  options={
                    near
                      ? [{ value: "near", label: "Closest first" }]
                      : sorts.map((sort) =>
                          sort.value === "name" &&
                          (tab === "classics" || tab === "people")
                            ? {
                                value: sort.value,
                                label:
                                  tab === "people"
                                    ? "Newest first"
                                    : "Best known",
                              }
                            : { ...sort },
                        )
                  }
                />
                <p>{said}</p>
              </Popover.Content>
            </Popover.Portal>
          </Popover.Root>
        </div>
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
            theirs.cards.map(({ item, mode, family, versions }) => (
              <article key={item.id} className="explore-card">
                <button
                  title={`${item.theme.name}, by ${item.theme.author}`}
                  onClick={() => onOpen(item, mode)}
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
            <button className="text-button" onClick={() => set({ tab: "all" })}>
              Look in All
            </button>
          )}
        </div>
      )}
      <a
        className="explore-credit"
        href="https://github.com/tinted-theming/schemes"
        target="_blank"
        rel="noopener noreferrer"
      >
        With Tinted Theming&rsquo;s collection (MIT)
      </a>
    </div>
  );
}
