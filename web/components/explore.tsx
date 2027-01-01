"use client";
import { readCode, showCode } from "@core/codes";
import {
  ChevronLeft,
  Contrast,
  Copy,
  GitFork,
  SlidersHorizontal,
  X,
  Pipette,
  Moon,
  Search,
  Share2,
  Star,
  Sun,
  Trash2,
} from "lucide-react";
import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
  type RefObject,
} from "react";
import { favoriteOf } from "@/lib/favorites";
import {
  colorCounts,
  colors,
  find,
  findSets,
  licensesOf,
  noFilters,
  setSorts,
  sorts,
  styles,
  tabsFor,
  type Filters,
  type Item,
} from "@/lib/explore";
import { CollectionInfo } from "./collection-info";
import { Choice } from "./ui/choice";
import { ThemedSelect } from "./ui/select";
import { ThemePreview } from "./theme-preview";

type Own = Item & { note: string; code?: string };
type Shown = Item & { code?: string };
type Props<T extends Shown, O extends Own> = {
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
  /** Whether there's a reason for Mine: an account, or a theme kept here. */
  hasMine: boolean;
  /** The starred ones, the last first. */
  favorites: string[];
  /** Whether a star or a theme of your own can be kept here. */
  canKeep: boolean;
  onStar: (favorite: string) => void;
  onEdit: (item: O) => void;
  onShare: (item: O) => void;
  onDelete: (item: O) => void;
  onCopyCode: (item: T | O) => void;
  onRemix: (item: T) => void;
  /** Something to say above the themes, such as what a typed code opens. */
  children?: ReactNode;
};

export function Explore<T extends Shown, O extends Own>({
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
  hasMine,
  favorites,
  canKeep,
  onStar,
  onEdit,
  onShare,
  onDelete,
  onCopyCode,
  onRemix,
  children,
}: Props<T, O>) {
  const set = (change: Partial<Filters>) =>
    onFilters({ ...filters, ...change });
  const star = (item: Shown) =>
    canKeep && (
      <StarButton
        name={item.theme.name}
        on={favorites.includes(favoriteOf(item))}
        onClick={() => onStar(favoriteOf(item))}
      />
    );
  const box = useRef<HTMLDivElement>(null),
    row = useRef<HTMLDivElement>(null);
  const shown = JSON.stringify(filters),
    last = useRef(shown);
  useLayoutEffect(() => {
    // Other themes start at the top; the same ones are where they were left.
    if (last.current !== shown) topRef.current = 0;
    last.current = shown;
    box.current!.scrollTop = topRef.current;
  }, [shown, topRef]);
  // Where nothing can be kept, those two tabs aren't there.
  const tab =
      canKeep || (filters.tab !== "favorites" && filters.tab !== "mine")
        ? filters.tab
        : "all",
    isMine = tab === "mine",
    isStarred = tab === "favorites",
    { collection } = filters,
    listing = tab === "collections" && !collection;
  // On a phone the open one can be past the edge.
  useEffect(() => {
    const show = () => {
      const it = row.current;
      const on = it?.querySelector<HTMLElement>("[aria-pressed=true]");
      if (!it || !on) return;
      const spare = it.clientWidth - on.offsetWidth;
      it.scrollLeft = on.offsetLeft - it.offsetLeft - spare / 2;
    };
    show();
    // The names get wider once their font is here.
    void document.fonts.ready.then(show);
  }, [tab]);
  // One that loses its star stays until the tab is opened again.
  const [stay, setStay] = useState<string[]>([]);
  const added = isStarred ? favorites.filter((one) => !stay.includes(one)) : [];
  if (added.length) setStay([...added, ...stay]);
  if (!isStarred && stay.length) setStay([]);
  const pool = useMemo((): (T | O)[] => {
    if (tab === "mine") return mine;
    if (tab !== "favorites") return items;
    const known = new Map(
      [...mine, ...items].map((item) => [favoriteOf(item), item]),
    );
    return stay.flatMap((one) => known.get(one) ?? []);
  }, [tab, items, mine, stay]);
  const found = useMemo(
    () => find(pool, { ...filters, tab }),
    [pool, filters, tab],
  );
  const { cards, count } = found;
  const own = new Set<T | O>(mine);
  const sets = useMemo(
    () => (listing ? findSets(items, filters) : []),
    [listing, items, filters],
  );
  const counts = useMemo(
    () => (open ? colorCounts(pool, { ...filters, tab }) : undefined),
    [open, pool, filters, tab],
  );
  // Every license there is here, and the one that's on.
  const had = useMemo(() => {
    const found = licensesOf([...mine, ...items]);
    return filters.license && !found.includes(filters.license)
      ? [...found, filters.license]
      : found;
  }, [mine, items, filters.license]);
  const typed = filters.q.trim(),
    near = /^#[0-9a-f]{6}$/i.test(typed) ? typed : filters.near;
  const cleared = { ...noFilters, tab, collection };
  const filtered = shown !== JSON.stringify(cleared);
  // The starters are here from the start, and first in All.
  const waiting = loading && !isMine,
    early = waiting && tab === "all" && !filtered;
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
    filters.style && {
      label: styles.find(({ value }) => value === filters.style)!.label,
      off: { style: "" as const },
    },
    filters.license && {
      label: filters.license,
      off: { license: "" as const },
    },
  ].filter((chip) => !!chip);
  const said = waiting
    ? "Loading themes"
    : listing
      ? `${sets.length} ${sets.length === 1 ? "collection" : "collections"}`
      : `${count} ${count === 1 ? "theme" : "themes"}${isMine ? (signedIn ? ", saved in your account" : ", saved in this browser") : ""}`;
  const best =
    tab === "favorites"
      ? "Last starred"
      : tab === "community"
        ? "Newest first"
        : "Best known";
  const modes = [
    { value: "all", label: "All", Icon: Contrast },
    { value: "light", label: "Light", Icon: Sun },
    { value: "dark", label: "Dark", Icon: Moon },
  ];
  const { Icon: ModeIcon } = modes.find(
    ({ value }) => value === (filters.mode || "all"),
  )!;
  // Colors, looks and words are for themes, not for the names of collections.
  const narrow = (change: Partial<Filters>) =>
    set(listing ? { ...change, tab: "all" } : change);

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
        <div className="explore-bar">
          <div
            className="explore-tabs"
            ref={row}
            role="group"
            aria-label="Themes to show"
          >
            {tabsFor({ canKeep, hasMine }, tab).map(({ id, label }) => (
              <button
                key={id}
                aria-pressed={tab === id}
                onClick={() => {
                  box.current!.scrollTop = 0;
                  set({ tab: id, family: "", collection: "" });
                }}
              >
                {label}
              </button>
            ))}
          </div>
          <ThemedSelect
            label="Light or dark"
            className="explore-mode"
            icon={<ModeIcon size={14} aria-hidden="true" />}
            value={filters.mode || "all"}
            onValueChange={(mode) =>
              set({ mode: mode === "all" ? "" : (mode as "light" | "dark") })
            }
            options={modes}
          />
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
                (e.target.value.trim() ? narrow : set)({ q: e.target.value })
              }
            />
          </label>
          <span className="explore-sort">
            Sort by
            <ThemedSelect
              label="Sort by"
              value={
                listing
                  ? filters.sets
                  : near
                    ? "near"
                    : isMine && filters.sort === "best"
                      ? "name"
                      : filters.sort
              }
              disabled={!!near && !listing}
              onValueChange={(sort) =>
                set(
                  listing
                    ? { sets: sort as Filters["sets"] }
                    : { sort: sort as Filters["sort"] },
                )
              }
              options={
                listing
                  ? [...setSorts]
                  : near
                    ? [{ value: "near", label: "Closest first" }]
                    : sorts
                        .filter(({ value }) => !isMine || value !== "best")
                        .map(({ value, label }) => ({
                          value,
                          label: value === "best" ? best : label,
                        }))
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
                    narrow({ color: filters.color === id ? "" : id, near: "" })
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
                    narrow({ near: e.target.value, color: "", q: "" })
                  }
                />
              </label>
            </div>
            <ThemedSelect
              label="Look"
              className="explore-style"
              value={filters.style || "any"}
              onValueChange={(style) =>
                narrow({
                  style: (style === "any" ? "" : style) as Filters["style"],
                })
              }
              options={[{ value: "any", label: "Any look" }, ...styles]}
            />
            <ThemedSelect
              label="License"
              className="explore-style"
              value={filters.license || "any"}
              onValueChange={(license) =>
                set({
                  license: (license === "any"
                    ? ""
                    : license) as Filters["license"],
                })
              }
              options={[
                { value: "any", label: "Any license" },
                ...had.map((value) => ({ value, label: value })),
              ]}
            />
          </div>
        )}
      </div>
      <div className="explore-results">
        <div className="explore-said">
          {tab === "collections" && collection && (
            <button
              className="explore-back"
              aria-label={`All collections, from ${collection}`}
              title="All collections"
              onClick={() => {
                box.current!.scrollTop = 0;
                set({ collection: "" });
              }}
            >
              <ChevronLeft size={16} aria-hidden="true" />
              {collection}
            </button>
          )}
          <span className="explore-count" aria-hidden="true">
            {said}
          </span>
          {tab === "collections" && collection && !waiting && (
            <CollectionInfo key={collection} name={collection} items={items} />
          )}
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
                onFilters({
                  ...cleared,
                  q: filters.q,
                  sort: filters.sort,
                  sets: filters.sets,
                  mode: filters.mode,
                })
              }
            >
              Clear all
            </button>
          )}
        </div>
        {children}
        {listing && !waiting && sets.length > 0 ? (
          <div className="explore-sets">
            {sets.map(({ name, cards: some, count: many, licenses }) => (
              <button
                key={name}
                onClick={() => {
                  box.current!.scrollTop = 0;
                  set({ collection: name });
                }}
              >
                <span>
                  {some.slice(0, 4).map(({ item }) => (
                    <ThemePreview
                      key={item.id}
                      size="tile"
                      theme={item.theme}
                    />
                  ))}
                </span>
                <strong>{name}</strong>
                <small>
                  {many} {many === 1 ? "theme" : "themes"} ·{" "}
                  {licenses.length > 2
                    ? `${licenses.length} licenses`
                    : licenses.join(", ")}
                </small>
              </button>
            ))}
          </div>
        ) : waiting || cards.length > 0 ? (
          <div className="explore-grid">
            {(!waiting || early) &&
              cards.map(({ item, family, versions }) =>
                own.has(item) ? (
                  <OwnCard
                    key={item.id}
                    item={item as O}
                    star={star(item)}
                    onEdit={onEdit}
                    onShare={onShare}
                    onDelete={onDelete}
                    onCopyCode={onCopyCode}
                  />
                ) : (
                  <article key={item.id} className="explore-card">
                    <button
                      title={`${item.theme.name}, by ${item.theme.author}`}
                      onClick={() => onOpen(item as T)}
                    >
                      <ThemePreview size="card" theme={item.theme} />
                      <strong>{item.theme.name}</strong>
                    </button>
                    <span className="explore-actions">
                      {versions > 1 && (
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
                      {star(item)}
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
                        onClick={() => onRemix(item as T)}
                      >
                        <GitFork size={14} />
                      </button>
                    </span>
                  </article>
                ),
              )}
            {waiting &&
              Array.from({ length: 15 }, (_, i) => (
                <div key={i} className="explore-card" aria-hidden="true">
                  <span className="theme-card" />
                </div>
              ))}
          </div>
        ) : (
          <div className="explore-none">
            <p>
              {isMine && !mine.length
                ? "Themes you save in the Studio show up here."
                : isStarred && !favorites.length
                  ? "Star a theme, and it's here next time."
                  : readCode(typed)
                    ? "No theme is called that, but it could be a code."
                    : tab === "community" && !filtered
                      ? "Nobody has published a theme yet."
                      : "Nothing here fits that."}
            </p>
            {tab !== "all" && (filtered || isStarred) && (
              <button
                className="text-button"
                onClick={() => set({ tab: "all", collection: "" })}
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

/** Makes a theme a favorite, or no longer one. */
export function StarButton({
  name,
  on,
  onClick,
  className,
}: {
  name: string;
  on: boolean;
  onClick: () => void;
  className?: string;
}) {
  return (
    <button
      className={className}
      title={on ? "Take out of favorites" : "Add to favorites"}
      aria-label={
        on ? `Take ${name} out of favorites` : `Add ${name} to favorites`
      }
      data-starred={on || undefined}
      onClick={onClick}
    >
      <Star size={14} fill={on ? "currentColor" : "none"} />
    </button>
  );
}

function OwnCard<O extends Own>({
  item,
  star,
  onEdit,
  onShare,
  onDelete,
  onCopyCode,
}: {
  item: O;
  star: ReactNode;
  onEdit: (item: O) => void;
  onShare: (item: O) => void;
  onDelete: (item: O) => void;
  onCopyCode: (item: O) => void;
}) {
  return (
    <article className="explore-card">
      <button
        title={`${item.note}${item.code ? `, ${showCode(item.code)}` : ""}`}
        aria-label={`Open ${item.theme.name} in Studio. ${item.note}`}
        onClick={() => onEdit(item)}
      >
        <ThemePreview size="card" theme={item.theme} />
        <strong>{item.theme.name}</strong>
      </button>
      <span className="explore-actions">
        {star}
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
  );
}
