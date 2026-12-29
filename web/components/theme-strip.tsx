"use client";
import { presets, type Theme } from "@core/theme";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useState } from "react";
import { looks } from "@/lib/explore";

const drawn = (theme: Theme) =>
  JSON.stringify(looks(theme).map((look) => look.colors));
const size = 6;
/** Themes to try, a page at a time. */
export function ThemeStrip({
  own,
  worn,
  onWear,
}: {
  own: Theme;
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
          <button
            key={id}
            aria-pressed={worn === id}
            onClick={() => onWear(id)}
          >
            <i aria-hidden="true">
              {looks(theme)
                .toSorted((x) => (x.mode === "light" ? -1 : 1))
                .map(({ mode, colors }) => (
                  <b key={mode} style={{ background: colors.background }}>
                    <b style={{ background: colors.accentFill }} />
                    <b style={{ background: colors.foreground }} />
                  </b>
                ))}
            </i>
            <span>{id === "studio" ? "Your Studio" : theme.name}</span>
          </button>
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
