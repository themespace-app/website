"use client";
import { useState } from "react";
import {
  foundApps,
  inFiles,
  isGroup,
  isOne,
  nameOf,
  pairName,
  pieceOf,
  title,
  wears,
  type Piece,
} from "@/lib/hub-demo";
import { useMeasured, widthOf } from "./measure";
import { Badge, Key, Tile, useRoom, Scroll } from "./parts";
import { QuickPopup } from "./quick";

/** A path from its end, as much as there's room for. */
function ending(path: string, room: number) {
  let shown = path,
    rest = path;
  while (widthOf(shown, 13) > room && rest.includes("/")) {
    rest = rest.slice(rest.indexOf("/") + 1);
    shown = `…/${rest}`;
  }
  return shown;
}
/** What to call the group an app is in, to that app. */
function groupOf(piece: Piece, app: string) {
  if (isOne(piece)) return title(piece);
  const [one, ...rest] = piece.apps
    .filter((other) => other !== app)
    .map(nameOf);
  if (!rest.length) return `a group with ${one}`;
  return `a group with ${one} and ${rest.length === 1 ? rest[0] : `${rest.length} more`}`;
}

export function Apps() {
  const { hub, act, width, covered } = useRoom();
  useMeasured();
  const narrow = width < 640,
    found = foundApps(hub);
  const wide = (width - 48 - (narrow ? 0 : 10)) / (narrow ? 1 : 2);
  const room = wide - 60 - widthOf("Add", 13.5, true) - 32 - 28;
  const apps = hub.pieces
    .flatMap((piece) => piece.apps)
    .toSorted((a, b) =>
      nameOf(a).toLowerCase() < nameOf(b).toLowerCase() ? -1 : 1,
    );
  return (
    <Scroll className="hb-page">
      <h2>Apps</h2>
      {found.length > 0 && (
        <>
          <h3 style={{ marginTop: 10 }}>Found on this computer</h3>
          <div
            className="hb-found"
            style={{ gridTemplateColumns: narrow ? undefined : "1fr 1fr" }}
          >
            {found.map((app) => {
              const { file, notes, installs } = inFiles[app];
              return (
                <div key={app} className="hb-app">
                  <Badge app={app} size={34} />
                  <span
                    title={[`Changes its theme in ${file}`, ...notes].join(
                      ". ",
                    )}
                  >
                    <b>{nameOf(app)}</b>
                    <small>
                      {installs ? "+ 1 extension" : ending(file, room)}
                    </small>
                  </span>
                  <Key
                    kind="accent"
                    text="Add"
                    name={`Add ${nameOf(app)}`}
                    className="hb-key hb-key-add"
                    onClick={() => act({ do: "add", app })}
                  />
                </div>
              );
            })}
          </div>
        </>
      )}
      <h3 style={{ marginTop: found.length ? 16 : 10 }}>
        On the Board, {apps.length}
      </h3>
      <div className="hb-found">
        {apps.map((app) => (
          <OnBoard key={app} app={app} narrow={narrow} />
        ))}
      </div>
      <p className="hb-how">
        An app with ThemeSpace built in appears here by itself, once you&apos;ve
        opened it. If one doesn&apos;t, turn on ThemeSpace Hub in its own
        settings.
      </p>
      <div style={{ height: 70 + covered }} />
    </Scroll>
  );
}

function OnBoard({ app, narrow }: { app: string; narrow: boolean }) {
  const { hub, act } = useRoom();
  const piece = pieceOf(hub.pieces, app)!,
    pair = wears(hub, piece),
    open = hub.opened === app,
    name = nameOf(app),
    known = inFiles[app];
  const group = isGroup(piece) ? `In ${groupOf(piece, app)}` : undefined;
  const [by, setBy] = useState<HTMLElement>();
  const change = (as?: string) => (
    <Key
      text="Change theme"
      name={as ?? `Change theme: ${name}`}
      aria-expanded={!!by}
      onClick={(e) => setBy(by ? undefined : e.currentTarget)}
    />
  );
  return (
    <div className="hb-app on-card">
      {by && (
        <QuickPopup by={by} piece={piece} close={() => setBy(undefined)} />
      )}
      <Badge app={app} size={34} />
      <span>
        <b>{name}</b>
        <small>
          {group && !narrow ? `${pairName(pair)}. ${group}` : pairName(pair)}
        </small>
      </span>
      {!narrow && (
        <>
          <Tile wears={pair} mode={hub.modes[app]} width={70} height={40} />
          {change(`Change ${name}'s theme`)}
        </>
      )}
      <Key
        // As wide as the other word, so nothing moves.
        style={{ minWidth: 71 }}
        text={open ? "Less" : "Details"}
        name={`${open ? "Less" : "Details"} on ${name}`}
        kind={open ? "on" : "plain"}
        aria-expanded={open}
        onClick={() => act({ do: "open details", app: open ? undefined : app })}
      />
      {open && (
        <div>
          {narrow && group && <p>{group}</p>}
          {known ? (
            <>
              <p>
                {pair
                  ? `The hub changed its theme in ${known.file}`
                  : `Nothing is changed yet. A theme goes in ${known.file}`}
              </p>
              {known.notes.map((note) => (
                <p key={note}>{note}</p>
              ))}
            </>
          ) : (
            <p>This window. It&apos;s always on the Board.</p>
          )}
          <span>
            {narrow && change()}
            <Key
              text="Show on Board"
              name={`Show on Board: ${name}`}
              onClick={() => act({ do: "show", app })}
            />
            {known?.restarts && (
              <Key text="Restart" name={`Restart: ${name}`} kind="faint" />
            )}
            {known && pair && (
              <Key
                text="Use its own theme"
                name={`Use its own theme: ${name}`}
                onClick={() => act({ do: "own", app })}
              />
            )}
            {known && (
              <Key
                text="Take off the hub"
                name={`Take off the hub: ${name}`}
                onClick={() => act({ do: "remove", app })}
              />
            )}
          </span>
        </div>
      )}
    </div>
  );
}
