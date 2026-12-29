"use client";
import type { Appearance } from "@core/theme";
import { useState } from "react";
import {
  changing,
  later,
  pairName,
  piecesInOrder,
  title,
  type Pair,
  type Piece,
} from "@/lib/hub-demo";
import { only, themeOf } from "@/lib/hub-themes";
import { Icon } from "./icons";
import { IconButton, Key, Popup, Row, Tile, useRoom } from "./parts";

function Words({ name, about }: { name: string; about: string }) {
  return (
    <span className="hb-dock-words">
      <b>{name}</b>
      <span>{about}</span>
    </span>
  );
}

/** What isn't saved, at the foot of every page. */
export function Dock({ width }: { width: number }) {
  const { hub, act, height } = useRoom();
  const [folded, setFolded] = useState(false);
  const pieces = piecesInOrder(hub).filter(({ id }) => hub.waiting[id]),
    ids = pieces.map(({ id }) => id);
  const lines = pieces.flatMap((piece) =>
    changing(hub, piece).map((mode) => ({ piece, mode })),
  );
  // Over the two modes of one, its name is said once.
  const one = pieces.length === 1 && lines.length > 1,
    narrow = width <= 420,
    folds = !(one && narrow);
  const answers = (
    ids: string[],
    about: string,
    mode?: Appearance,
    more = "",
  ) => (
    <span className="hb-keys">
      <Key
        text={`Reject${more}`}
        name={`Reject${more}${about}`}
        onClick={() => act({ do: "reject", ids, mode })}
      />
      <Key
        kind="accent"
        text={`Accept${more}`}
        name={`Accept${more}${about}`}
        onClick={() => act({ do: "accept", ids, mode })}
      />
    </span>
  );
  return (
    <>
      {hub.preview && (
        <div className="hb-dock-row" style={{ height: 54 }}>
          {width > 420 && (
            <Tile
              wears={{ light: hub.preview, dark: hub.preview }}
              width={52}
              height={32}
            />
          )}
          <Words
            name={`Previewing ${themeOf(hub.preview).name}`}
            about="Only the hub wears it."
          />
          <span className="hb-keys">
            <PutOn theme={hub.preview} />
            <Key
              text="Stop"
              onClick={() => act({ do: "preview", theme: undefined })}
            />
          </span>
        </div>
      )}
      {lines.length > 1 && (
        <div className="hb-dock-row" style={{ height: 56 }}>
          {folds && (
            <IconButton
              of={folded ? "up" : "down"}
              name={folded ? "Show the changes" : "Hide the changes"}
              onClick={() => setFolded(!folded)}
            />
          )}
          <Words
            name={one ? title(pieces[0]) : `${lines.length} changes`}
            about={
              folds
                ? pieces.some((piece) => later(piece).length)
                  ? "Not saved. Some apps only change once accepted."
                  : "Shown on your apps, but not saved."
                : "Light and dark"
            }
          />
          {one
            ? answers(
                ids,
                `${narrow ? " both" : ""} changes to ${title(pieces[0])}`,
                undefined,
                narrow ? "" : " both",
              )
            : answers(ids, "", undefined, " all")}
        </div>
      )}
      {!(folds && folded && lines.length > 1) && lines.length > 0 && (
        <div
          className="hb-dock-lines"
          style={{ maxHeight: Math.max(110, height * 0.4) }}
        >
          {lines.map(({ piece, mode }) => {
            const now = hub.waiting[piece.id];
            return (
              <div
                key={piece.id + mode}
                className="hb-dock-row"
                style={{ height: one ? 44 : 52 }}
              >
                {mode && <Icon of={mode === "light" ? "sun" : "moon"} />}
                {!narrow && (
                  <span className="hb-dock-tiles">
                    <Tile
                      wears={piece.wears}
                      mode={piece.wears && mode}
                      width={mode ? 34 : 52}
                      height={30}
                    />
                    <Icon of="arrow" />
                    <Tile
                      wears={now}
                      mode={mode}
                      width={mode ? 34 : 52}
                      height={30}
                    />
                  </span>
                )}
                {one ? (
                  <b className="hb-dock-how">
                    {how(piece, now, mode, true, narrow)}
                  </b>
                ) : (
                  <Words
                    name={title(piece)}
                    about={how(piece, now, mode, false, narrow)}
                  />
                )}
                {answers(
                  [piece.id],
                  ` the${mode ? ` ${mode}` : ""} change to ${title(piece)}`,
                  mode,
                )}
              </div>
            );
          })}
        </div>
      )}
    </>
  );
}
function how(
  piece: Piece,
  pair: Pair,
  mode: Appearance | undefined,
  one: boolean,
  narrow: boolean,
) {
  const name = (of: Pair) => (mode ? themeOf(of[mode]).name : pairName(of));
  const now = name(pair),
    was = piece.wears && name(piece.wears),
    waits = later(piece);
  if (one && narrow) return now;
  if (was && (one || !waits.length)) return `${was} to ${now}`;
  if (waits.length === piece.apps.length) return `${now}, once you accept it`;
  if (waits.length === 1) return `${now}. ${waits[0]} waits for Accept`;
  return `${now}. ${waits.length} wait for Accept`;
}

/** A button for the groups and apps someone can put a theme on. */
export function PutOn({ theme: id }: { theme: string }) {
  const { hub, act } = useRoom();
  const [by, setBy] = useState<HTMLElement>();
  const theme = themeOf(id),
    mode = only(theme);
  const close = () => setBy(undefined);
  return (
    <>
      <Key
        kind="accent"
        text="Put on…"
        name={`Put ${theme.name} on`}
        aria-haspopup="menu"
        aria-expanded={!!by}
        onClick={(e) => setBy(by ? undefined : e.currentTarget)}
      />
      {by && (
        <Popup
          by={by}
          close={close}
          label={`Put ${theme.name} on`}
          className="hb-list-popup"
        >
          <b>Put {theme.name} on</b>
          <small>
            {mode
              ? `For ${mode} mode. It has no ${mode === "light" ? "dark" : "light"} version.`
              : "For light and dark mode"}
          </small>
          <div>
            {piecesInOrder(hub).map((piece) => (
              <Row
                key={piece.id}
                text={title(piece)}
                onClick={() => {
                  close();
                  act({ do: "put on", id: piece.id, theme: id });
                }}
              />
            ))}
          </div>
        </Popup>
      )}
    </>
  );
}
