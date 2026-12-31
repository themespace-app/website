"use client";
import type { Theme } from "@core/theme";
import { ChevronLeft, Search } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import {
  collections,
  find,
  noFilters,
  tabs,
  type Filters,
  type Item,
} from "@/lib/explore";
import { favoriteOf } from "@/lib/favorites";
import { ThemeTile } from "./theme-preview";

type Listed = Item & { code?: string };
/** Every theme there is to pick from, as Explore has them. */
export type Shelf = {
  items: Listed[];
  mine: Listed[];
  favorites: string[];
  /** Whether a star or a theme of your own can be kept here. */
  canKeep: boolean;
  /** The built-in collection is still on its way. */
  loading: boolean;
  load: () => void;
};

/** Under their own name, versions are told apart by the rest of theirs. */
const shortened = (name: string, under: string) => {
  const rest = name.slice(under.length).replace(/^[ ,]+/, "");
  return under &&
    rest &&
    /^[ ,]/.test(name.slice(under.length)) &&
    name.startsWith(under)
    ? rest[0].toUpperCase() + rest.slice(1)
    : name;
};

/** Explore's tabs and search in a narrow column. */
export function ThemePicker({
  shelf,
  isOn,
  onPick,
}: {
  shelf: Shelf;
  isOn: (item: Listed) => boolean;
  onPick: (item: { id: string; theme: Theme }) => void;
}) {
  const { items, mine, favorites, canKeep, loading, load } = shelf;
  const [filters, setFilters] = useState<Filters>(noFilters);
  const top = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (loading) load();
    // Once, when it opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const open = (change: Partial<Filters>) => {
    setFilters({ ...filters, collection: "", family: "", ...change });
    top.current!.parentElement!.scrollTop = 0;
  };
  const { tab, collection, family, q } = filters,
    inside = collection || family,
    listing = tab === "collections" && !collection;
  const cards = useMemo(() => {
    if (listing) return [];
    const known = new Map(
      [...mine, ...items].map((item) => [favoriteOf(item), item]),
    );
    const pool =
      tab === "mine"
        ? mine
        : tab === "favorites"
          ? favorites.flatMap((one) => known.get(one) ?? [])
          : items;
    return find(pool, filters).cards;
  }, [listing, tab, items, mine, favorites, filters]);
  const sets = useMemo(
    () =>
      listing
        ? collections
            .map((name) => ({
              name,
              ...find(items, { ...filters, collection: name }),
            }))
            .filter(({ count }) => count > 0)
        : [],
    [listing, items, filters],
  );
  return (
    <div className="theme-picker" ref={top}>
      <div className="theme-picker-head">
        <div className="explore-tabs" role="group" aria-label="Themes to show">
          {tabs
            .filter(
              ({ id }) => canKeep || (id !== "favorites" && id !== "mine"),
            )
            .map(({ id, label }) => (
              <button
                key={id}
                aria-pressed={tab === id}
                onClick={() => open({ tab: id })}
              >
                {label}
              </button>
            ))}
        </div>
        <label className="explore-search">
          <Search size={14} aria-hidden="true" />
          <input
            aria-label="Search themes"
            placeholder="Name, author or color"
            value={q}
            onChange={(e) =>
              open({
                q: e.target.value,
                collection,
                family,
                // Words are for themes, not for the names of collections.
                ...(listing && e.target.value.trim() ? { tab: "all" } : {}),
              })
            }
          />
        </label>
        {inside && (
          <button
            className="app-back"
            aria-label={`Back, from ${inside}`}
            onClick={() => open({})}
          >
            <ChevronLeft size={14} aria-hidden="true" />
            {inside}
          </button>
        )}
      </div>
      {listing ? (
        <div className="theme-picker-tiles">
          {sets.map(({ name, cards: some, count }) => (
            <div key={name}>
              <ThemeTile
                theme={some[0].item.theme}
                name={name}
                on={false}
                onClick={() => open({ collection: name })}
              />
              <small>
                {count} {count === 1 ? "theme" : "themes"}
              </small>
            </div>
          ))}
        </div>
      ) : (
        <div className="theme-picker-tiles">
          {cards.map(({ item, family: of, versions }) => (
            <div key={item.id}>
              <ThemeTile
                theme={item.theme}
                name={shortened(item.theme.name, inside)}
                on={isOn(item)}
                onClick={() => onPick(item)}
              />
              {versions > 1 && (
                <button
                  className="text-button"
                  aria-label={`Show all ${versions} versions of ${of}`}
                  onClick={() => open({ family: of })}
                >
                  {versions} versions
                </button>
              )}
            </div>
          ))}
        </div>
      )}
      {loading ? (
        <p role="status">Loading themes</p>
      ) : (
        !listing &&
        !cards.length && (
          <p role="status">
            {q.trim()
              ? `No theme matches "${q.trim()}".`
              : tab === "favorites"
                ? "Star a theme in Explore, and it's here."
                : "Themes you save are here."}
          </p>
        )
      )}
    </div>
  );
}
