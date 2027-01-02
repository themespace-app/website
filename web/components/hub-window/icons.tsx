import type { ReactNode } from "react";

/*
 * The hub's own icons, from src/window/look.rs in themespace-app/hub: the same
 * points, around the middle of a 24 pixel box.
 */
const box = (x: number, y: number, w: number, h: number, rx = 2) => (
  <rect x={x} y={y} width={w} height={h} rx={rx} />
);
const clock = (
  <path d="M-7.57 -3.86A8.5 8.5 0 1 1 -8.08 2.63M-9.17 -8.86L-7.57 -3.86L-2.57 -4.46M0 -4.8V.4L3.6 2.4" />
);
const dot = (x: number, y: number, r: number, fill = "currentColor") => (
  <circle cx={x} cy={y} r={r} fill={fill} stroke="none" />
);
const undo = "M-6.8 -2.2H2.8A4.2 4.2 0 0 1 2.8 6.2H-.5M-3 -6L-6.8 -2.2L-3 1.6";
const star =
  "M0 -6.4L1.82 -2.11L6.47 -1.7L2.95 1.36L4 5.9L0 3.5L-4 5.9L-2.95 1.36L-6.47 -1.7L-1.82 -2.11Z";
const copy = (
  <>
    {box(-2.5, -2.5, 9, 9)}
    <path d="M-4 3H-6.5V-6.5H3V-4" />
  </>
);

const icons = {
  board: {
    width: 1.7,
    art: (
      <>
        {box(-9, -8, 11, 7, 1)}
        {box(5, -8, 4, 7, 1)}
        {box(-9, 2, 4, 6, 1)}
        {box(-2, 2, 11, 6, 1)}
      </>
    ),
  },
  themes: {
    width: 1.7,
    art: (
      <>
        {box(-9.5, -7.5, 19, 15)}
        <path d="M0 -7.5V7.5M-6.5 -3H-3M3 -3H6.5M-6.5 1H-3M3 1H6.5" />
      </>
    ),
  },
  apps: {
    width: 1.7,
    art: (
      <>
        {box(-8, -8, 6.5, 6.5, 1)}
        {box(1.5, -8, 6.5, 6.5, 1)}
        {box(-8, 1.5, 6.5, 6.5, 1)}
        <path d="M.8 4.8H8.8M4.8 .8V8.8" />
      </>
    ),
  },
  looks: {
    width: 1.7,
    art: (
      <path d="M0 -8.5L9 -3.5L0 1.5L-9 -3.5ZM-9 .5L0 5.5L9 .5M-9 5L0 10L9 5" />
    ),
  },
  history: { width: 1.7, art: clock },
  settings: {
    width: 1.7,
    art: (
      <>
        <path d="M-9 -4.5H9M-9 4.5H9" />
        <circle cx="3.5" cy="-4.5" r="3" fill="var(--behind)" />
        <circle cx="-3.5" cy="4.5" r="3" fill="var(--behind)" />
      </>
    ),
  },
  person: {
    width: 1.76,
    art: (
      <>
        <circle cy="-3.84" r="4.16" />
        <path d="M-7.68 8.96A7.68 6.4 0 0 1 7.68 8.96" />
      </>
    ),
  },
  sun: {
    width: 1.5,
    art: (
      <>
        {dot(0, 0, 3.2)}
        <path d="M5.2 0H7M-5.2 0H-7M0 5.2V7M0 -5.2V-7M3.68 3.68L4.95 4.95M-3.68 3.68L-4.95 4.95M3.68 -3.68L4.95 -4.95M-3.68 -3.68L-4.95 -4.95" />
      </>
    ),
  },
  moon: {
    width: 0,
    art: (
      <>
        {dot(0, 0, 6)}
        {dot(3, -2.6, 5, "var(--behind)")}
      </>
    ),
  },
  /** Light and dark, both. */
  half: {
    width: 0,
    art: (
      <>
        {dot(0, 0, 5.5)}
        <path d="M0 -4.2A4.2 4.2 0 0 1 0 4.2Z" fill="var(--behind)" />
      </>
    ),
  },
  star: { width: 1.3, art: <path d={star} /> },
  starred: { width: 1.3, art: <path d={star} fill="currentColor" /> },
  check: { width: 1.8, art: <path d="M-5 .5L-1.5 4L5 -3.5" /> },
  "small down": { width: 1.6, art: <path d="M-3 -1.5L0 1.5L3 -1.5" /> },
  more: {
    width: 0,
    art: (
      <>
        {dot(-5.5, 0, 1.7)}
        {dot(0, 0, 1.7)}
        {dot(5.5, 0, 1.7)}
      </>
    ),
  },
  down: { width: 2, art: <path d="M-4.5 -2.3L0 2.3L4.5 -2.3" /> },
  up: { width: 2, art: <path d="M-4.5 2.3L0 -2.3L4.5 2.3" /> },
  left: { width: 2, art: <path d="M2.3 -4.5L-2.3 0L2.3 4.5" /> },
  arrow: { width: 1.7, art: <path d="M-6 0H6M2 -4L6 0L2 4" /> },
  copy: { width: 1.5, art: copy },
  share: {
    width: 1.5,
    art: <path d="M0 -6.5V2.5M-3.5 -3.2L0 -6.7L3.5 -3.2M-6 1.5V6.5H6V1.5" />,
  },
  open: {
    width: 1.5,
    art: <path d="M-2.2 -6H-6V-2.2M2.2 -6H6V-2.2M2.2 6H6V2.2M-2.2 6H-6V2.2" />,
  },
  undo: { width: 1.8, art: <path d={undo} /> },
  "undo to": {
    width: 1.8,
    art: (
      <g transform="translate(2)">
        <path d={undo} />
        <path d="M-7.6 -6L-11.4 -2.2L-7.6 1.6" />
      </g>
    ),
  },
  redo: { width: 1.8, art: <path d={undo} transform="scale(-1 1)" /> },
  "redo to": {
    width: 1.8,
    art: (
      <g transform="scale(-1 1) translate(2)">
        <path d={undo} />
        <path d="M-7.6 -6L-11.4 -2.2L-7.6 1.6" />
      </g>
    ),
  },
  // What a menu's lines have in front of them.
  "sign start": {
    width: 1.5,
    art: <path d="M-1.5 -6H-6V6H6V1.5M-.5 .5L6 -6M1.8 -6H6V-1.8" />,
  },
  "sign theme": {
    width: 1.5,
    art: (
      <>
        {box(-7, -5.5, 14, 11)}
        <path d="M0 -5.5V5.5M3 -1.5H4.8M-4.8 -1.5H-3" />
      </>
    ),
  },
  "sign copy": { width: 1.5, art: copy },
  "sign paste": {
    width: 1.5,
    art: (
      <>
        {box(-5.5, -4.5, 11, 11.5)}
        <path d="M-2.5 -4.5V-7H2.5V-4.5M-2.5 1.5H2.5" />
      </>
    ),
  },
  "sign group": {
    width: 1.5,
    art: (
      <>
        {box(-6.5, -6.5, 8.5, 8.5)}
        {box(-2, -2, 8.5, 8.5)}
      </>
    ),
  },
  "sign out": {
    width: 1.5,
    art: <path d="M0 -6H-6V6H0M-1.5 0H6.5M3 -3.5L6.5 0L3 3.5" />,
  },
  "sign in": {
    width: 1.5,
    art: <path d="M0 -6H6V6H0M-6.5 0H2M-1.5 -3.5L2 0L-1.5 3.5" />,
  },
  "sign add": { width: 1.5, art: <path d="M-5.5 0H5.5M0 -5.5V5.5" /> },
  "sign look": {
    width: 1.5,
    art: <path d="M0 -6.5L7 -2.7L0 1.1L-7 -2.7ZM-7 1.7L0 5.5L7 1.7" />,
  },
  "sign history": { width: 1.92, art: <g transform="scale(.78)">{clock}</g> },
  "sign rename": { width: 1.5, art: <path d="M-6 6L-5 2L3 -6L6 -3L-2 5Z" /> },
  "sign split": {
    width: 1.5,
    art: (
      <path d="M0 -6V6M-3 0H-7.5M-5 -2.5L-7.5 0L-5 2.5M3 0H7.5M5 -2.5L7.5 0L5 2.5" />
    ),
  },
  "sign back": { width: 1.8, art: <path d={undo} /> },
  "sign again": { width: 1.8, art: <path d={undo} transform="scale(-1 1)" /> },
  "sign remove": {
    width: 1.5,
    art: <path d="M-4.5 -4.5L4.5 4.5M4.5 -4.5L-4.5 4.5" />,
  },
} satisfies Record<string, { width: number; art: ReactNode }>;
export type IconName = keyof typeof icons;

export function Icon({ of }: { of: IconName }) {
  const { width, art } = icons[of];
  return (
    <svg
      className="hb-icon"
      viewBox="-12 -12 24 24"
      strokeWidth={width}
      aria-hidden="true"
    >
      {art}
    </svg>
  );
}
