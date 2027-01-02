"use client";
import { presets, type Theme } from "@core/theme";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useState } from "react";
import { looks } from "@/lib/explore";
import { ThemeTile } from "./theme-preview";

const drawn = (theme: Theme) =>
  JSON.stringify(looks(theme).map((look) => look.colors));
const size = 6;
/** Themes to try, a page at a time. */
export function ThemeStrip({
  own,
  name: ownName,
  worn,
  onWear,
}: {
  own: Theme;
  /** What the first one is called. */
  name: string;
  worn: string;
  onWear: (id: string) => void;
}) {
  const all = [
    { id: "studio", theme: own },
    // The Studio starts with one of these; it's not shown twice.
    ...presets
      .filter((theme) => worn === theme.id || drawn(theme) !== drawn(own))
      .map((theme) => ({ id: theme.id, theme })),
  ];
  const [page, setPage] = useState(() =>
    Math.floor(
      Math.max(
        0,
        all.findIndex((t) => t.id === worn),
      ) / size,
    ),
  );
  const pages = Math.ceil(all.length / size);
  return (
    <div className="theme-strip">
      <button
        className="icon-button"
        aria-label="Earlier themes"
        disabled={!page}
        onClick={() => setPage(page - 1)}
      >
        <ChevronLeft size={16} />
      </button>
      <div>
        {all.slice(page * size, page * size + size).map(({ id, theme }) => (
          <ThemeTile
            key={id}
            theme={theme}
            name={id === "studio" ? ownName : theme.name}
            on={worn === id}
            onClick={() => onWear(id)}
          />
        ))}
      </div>
      <button
        className="icon-button"
        aria-label="More themes"
        disabled={page === pages - 1}
        onClick={() => setPage(page + 1)}
      >
        <ChevronRight size={16} />
      </button>
    </div>
  );
}
