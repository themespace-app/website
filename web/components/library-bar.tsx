import { Search } from "lucide-react";
import type { Appearance, Theme } from "@core/theme";
import type { ReactNode } from "react";
import { Choice } from "./ui/choice";

/** Search, kinds and sides over a set of components, and how many it shows. */
export function LibraryBar({
  query,
  onQuery,
  kinds,
  kind,
  onKind,
  theme,
  side,
  onSide,
  count,
  children,
}: {
  query: string;
  onQuery: (query: string) => void;
  kinds: string[];
  kind: string;
  onKind: (kind: string) => void;
  theme: Theme;
  side: Appearance;
  onSide: (side: Appearance) => void;
  count: number;
  /** Where they come from. */
  children: ReactNode;
}) {
  return (
    <>
      <div className="explore-find library-bar">
        <label className="explore-search">
          <Search size={14} aria-hidden="true" />
          <input
            aria-label="Find a component"
            placeholder="Find a component"
            value={query}
            onChange={(e) => onQuery(e.target.value)}
          />
        </label>
        <Choice
          label="Kinds of components"
          value={kind}
          options={kinds.map((name) => [name, name])}
          onChange={onKind}
        />
        {theme.modes.light && theme.modes.dark && (
          <Choice
            label="Show in"
            value={side}
            options={[
              ["light", "Light"],
              ["dark", "Dark"],
            ]}
            onChange={onSide}
          />
        )}
      </div>
      <div className="explore-said">
        <span className="explore-count" role="status">
          {count} {count === 1 ? "component" : "components"}
        </span>
        {children}
      </div>
    </>
  );
}
