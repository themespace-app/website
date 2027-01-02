"use client";
import { useEffect, useRef, useState } from "react";
import {
  lookIsOn,
  pairName,
  title,
  type Look,
  type Piece,
} from "@/lib/hub-demo";
import { Icon } from "./icons";
import { Key, Popup, Row, Tile, useRoom, Scroll } from "./parts";

const GAP = 14;
/** How big an app is in a picture. The first with room for all of them. */
const TILES = [
  [56, 40],
  [43, 31],
  [35, 25],
  [27, 19],
];
const EDGE = 5,
  NEAR = 3,
  APART = 6,
  MORE = 34;

/** Where each group goes, and how many tiles are in it, for as many as fit. */
function plates(
  [width, height]: number[],
  [tile, tall]: number[],
  pieces: Piece[],
) {
  const step = tile + NEAR,
    most = Math.trunc((width - MORE - EDGE * 2 + NEAR) / step),
    high = tall + EDGE * 2;
  const done: { x: number; y: number; w: number; tiles: number }[] = [];
  let x = 0,
    y = 0;
  for (const [i, piece] of pieces.entries()) {
    const tiles = Math.min(most, piece.apps.length),
      w = tiles * step - NEAR + EDGE * 2;
    const isLast = y + high * 2 + APART > height;
    const room = isLast && i + 1 < pieces.length ? width - MORE : width;
    if (x > 0 && x + w > room) {
      if (isLast) break;
      x = 0;
      y += high + APART;
    }
    done.push({ x, y, w, tiles });
    x += w + APART;
  }
  // In the middle, from top to bottom.
  const spare = (height - y - high) / 2;
  return done.map((plate) => ({ ...plate, y: plate.y + spare }));
}

export function Looks() {
  const { hub, act, width: page, covered } = useRoom();
  const width = page - 48,
    columns = Math.max(1, Math.trunc((width + GAP) / (290 + GAP))),
    wide = (width + GAP) / columns - GAP;
  return (
    <Scroll className="hb-page">
      <div className="hb-looks-top">
        <h2>Looks</h2>
        <Key
          kind="accent"
          text="Save this look"
          onClick={() => act({ do: "save look" })}
        />
      </div>
      <p className="hb-looks-about">
        A look is the whole Board: every group and what it wears. Put one on to
        change everything at once.
        {!hub.looks.length && " Save the one your apps have now to start."}
      </p>
      <div
        className="hb-looks"
        style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}
      >
        {hub.looks.map((look, i) => (
          <Card key={look.name} look={look} i={i} width={wide} />
        ))}
      </div>
      <div style={{ height: 70 + covered }} />
    </Scroll>
  );
}

function Card({ look, i, width }: { look: Look; i: number; width: number }) {
  const { hub, act } = useRoom();
  const [by, setBy] = useState<HTMLElement>();
  const [naming, setNaming] = useState(false);
  const inner = [width - 16 - 18, 118 - 18],
    all = look.pieces.length;
  const sizes = TILES.map((tile) => ({
    tile,
    shown: plates(inner, tile, look.pieces),
  }));
  const { tile, shown } =
    sizes.find(({ shown }) => shown.length === all) ?? sizes.at(-1)!;
  const last = shown.at(-1)!;
  const close = () => setBy(undefined);
  const told = [
    look.name,
    ...look.pieces.map((piece) => `${title(piece)}: ${pairName(piece.wears)}`),
  ].join("\n");
  return (
    <article className="hb-look on-card">
      <div role="img" aria-label={told} title={told}>
        {shown.map(({ x, y, w, tiles }, n) => (
          <span
            key={n}
            style={{ left: 9 + x, top: 9 + y, width: w, height: tile[1] + 10 }}
          >
            {look.pieces[n].apps.slice(0, tiles).map((app) => (
              <Tile
                key={app}
                wears={look.pieces[n].wears}
                width={tile[0]}
                height={tile[1]}
              />
            ))}
          </span>
        ))}
        {shown.length < all && (
          <b
            style={{
              left: 9 + last.x + last.w + 8,
              top: 9 + last.y,
              lineHeight: `${tile[1] + 10}px`,
            }}
          >
            +{all - shown.length}
          </b>
        )}
      </div>
      <footer>
        {naming ? (
          <NameLook look={look} i={i} done={() => setNaming(false)} />
        ) : (
          <b>{look.name}</b>
        )}
        {lookIsOn(hub, look) ? (
          <small>On now</small>
        ) : (
          <Key
            text="Put on"
            name={`Put on ${look.name}`}
            onClick={() => act({ do: "put on look", i })}
          />
        )}
        <button
          type="button"
          className="hb-icon-button"
          aria-label={`More for ${look.name}`}
          title={`More for ${look.name}`}
          aria-haspopup="menu"
          aria-expanded={!!by}
          onClick={(e) => setBy(by ? undefined : e.currentTarget)}
        >
          <Icon of="more" />
        </button>
      </footer>
      {by && (
        <Popup
          by={by}
          close={close}
          label={look.name}
          className="hb-list-popup"
        >
          <b>{look.name}</b>
          <small>A saved look</small>
          <div>
            <Row
              text="Rename"
              onClick={() => {
                close();
                setNaming(true);
              }}
            />
            <Row
              text="Delete"
              onClick={() => {
                close();
                act({ do: "delete look", i });
              }}
            />
          </div>
        </Popup>
      )}
    </article>
  );
}

function NameLook({
  look,
  i,
  done,
}: {
  look: Look;
  i: number;
  done: () => void;
}) {
  const { act } = useRoom();
  const [name, setName] = useState(look.name);
  const input = useRef<HTMLInputElement>(null);
  const over = useRef(false);
  useEffect(() => input.current!.focus({ preventScroll: true }), []);
  return (
    <input
      ref={input}
      className="hb-naming"
      value={name}
      maxLength={40}
      placeholder="Name this look"
      aria-label="Look name"
      onChange={(e) => setName(e.target.value)}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Escape") over.current = true;
        if (e.key === "Escape" || e.key === "Enter") e.currentTarget.blur();
      }}
      onBlur={() => {
        if (!over.current) act({ do: "name look", i, name });
        done();
      }}
    />
  );
}
