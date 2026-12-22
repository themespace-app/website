import type { ReactNode } from "react";
import type { Appearance, Theme } from "../../../web/lib/theme";
import { circle } from "../core/preview";
import { appearances, codeFor, has, isOwn, uses, type Added, type Settings } from "../core/settings";
import type { Catalog } from "../core/catalog";
import { Customize, Edit, Moon, Remove, Share, Sun } from "./icons";
import { Menu, type MenuItem } from "./menu";
import { useThemeSpace } from "./provider";

/** A theme to show. */
export type Card = Added & {
  /** It's on ThemeSpace, and not in this app until someone uses it. */
  found?: boolean;
};
export function cardOf(settings: Settings, theme: Theme, catalog: Catalog): Card {
  const code = codeFor(settings, theme.id, catalog),
    mine = settings.added.find((a) => a.theme.id === theme.id);
  return { theme, ...(code && { code }), ...(mine?.private && { private: true }) };
}

/** What someone can do with a card, besides using it. Left out when the app says so. */
export type Actions = {
  customize: (theme: Theme) => void;
  edit: (theme: Theme) => void;
  copyCode: (card: Card) => void;
  copyJson: (theme: Theme) => void;
  remove: (theme: Theme) => void;
  /** Only online. */
  copyLink?: (card: Card) => void;
  upload?: (theme: Theme) => void;
};

export function Cards({
  list,
  browsing = false,
  actions,
  onUse,
}: {
  list: Card[];
  browsing?: boolean;
  actions?: Actions;
  onUse: (card: Card, only?: Appearance) => void;
}) {
  const { settings } = useThemeSpace();
  return (
    <ul className="tsp-cards">
      {list.map((card) => {
        const { theme } = card;
        const halves = appearances.filter((a) => has(theme, a));
        return (
          <li key={card.found ? card.code : theme.id} className="tsp-card">
            <div className="tsp-circles">
              {halves.map((appearance) => {
                const on = uses(settings, theme.id, appearance);
                return (
                  <button
                    key={appearance}
                    type="button"
                    className="tsp-circle"
                    aria-label={`Use ${theme.name} for ${appearance}`}
                    title={`Use for ${appearance} only`}
                    aria-pressed={on}
                    onClick={() => onUse(card, appearance)}
                  >
                    <span className="tsp-picture" style={circle(theme, appearance)} />
                    {on && <i>{appearance === "light" ? <Sun /> : <Moon />}</i>}
                  </button>
                );
              })}
            </div>
            <div className="tsp-name">
              <button
                type="button"
                className="tsp-use"
                aria-pressed={halves.every((a) => uses(settings, theme.id, a))}
                onClick={() => onUse(card)}
              >
                {theme.name}
              </button>
              {browsing && <p>By {theme.author}</p>}
            </div>
            {actions && (
              <CardTools card={card} own={!card.found && isOwn(settings, theme.id)} {...actions} />
            )}
          </li>
        );
      })}
    </ul>
  );
}

/** A theme someone brought, before they decide. */
export function Found({ card: { theme } }: { card: Card }) {
  return (
    <div className="tsp-card tsp-found">
      <div className="tsp-circles">
        {appearances
          .filter((a) => has(theme, a))
          .map((a) => (
            <span
              key={a}
              className="tsp-picture"
              role="img"
              aria-label={`${theme.name} in ${a}`}
              style={circle(theme, a)}
            />
          ))}
      </div>
      <div className="tsp-name">
        <strong>{theme.name}</strong>
        <p>By {theme.author}</p>
      </div>
    </div>
  );
}

export function Tool({
  hint,
  label = hint,
  onClick,
  children,
}: {
  hint: string;
  /** What it's called aloud. */
  label?: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button type="button" className="tsp-tool" title={hint} aria-label={label} onClick={onClick}>
      {children}
    </button>
  );
}

function CardTools({ card, own, ...on }: Actions & { card: Card; own: boolean }) {
  const { theme, code } = card,
    { name } = theme;
  const upload = own && !code && on.upload;
  const items: MenuItem[] = [
    // A private theme's page opens for nobody else.
    ...(code && on.copyLink && !card.private
      ? [{ label: "Copy link", run: () => on.copyLink!(card) }]
      : []),
    ...(code ? [{ label: "Copy theme code", run: () => on.copyCode(card) }] : []),
    { label: "Copy as JSON", run: () => on.copyJson(theme) },
    ...(upload ? [{ label: "Upload to ThemeSpace", run: () => upload(theme) }] : []),
  ];
  return (
    <div className="tsp-tools">
      <Tool
        hint="Customize as new theme"
        label={`Customize ${name} as new theme`}
        onClick={() => on.customize(theme)}
      >
        <Customize />
      </Tool>
      {own && (
        <Tool hint="Edit" label={`Edit ${name}`} onClick={() => on.edit(theme)}>
          <Edit />
        </Tool>
      )}
      {items.length > 1 ? (
        <Menu hint="Share" label={`Share ${name}`} items={items}>
          <Share />
        </Menu>
      ) : (
        // There's one thing to copy, so no menu.
        <Tool hint="Copy as JSON" label={`Copy ${name} as JSON`} onClick={items[0].run!}>
          <Share />
        </Tool>
      )}
      {own && (
        <Menu
          hint="Remove"
          label={`Remove ${name}`}
          items={[
            { label: `Remove ${name}?` },
            { label: "Remove theme", danger: true, run: () => on.remove(theme) },
            { label: "Cancel", run: () => {} },
          ]}
        >
          <Remove />
        </Menu>
      )}
    </div>
  );
}
