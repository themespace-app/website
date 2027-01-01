"use client";
import { useSyncExternalStore } from "react";
import { usual, type Way } from "@/lib/apps";

const KEY = "themespace:ways",
  heard = new Set<() => void>();
let order: Way[] | undefined;

function read(): Way[] {
  if (order) return order;
  try {
    const kept = (localStorage.getItem(KEY) ?? "").split(",") as Way[];
    if (kept.length === usual.length && usual.every((id) => kept.includes(id)))
      order = kept;
  } catch {}
  return (order ??= usual);
}
function keep(next: Way[]) {
  order = next;
  try {
    localStorage.setItem(KEY, next.join());
  } catch {}
  heard.forEach((tell) => tell());
}
const listen = (tell: () => void) => {
  heard.add(tell);
  return () => void heard.delete(tell);
};
/** The ways someone likes to add a theme, best first, here and the next time. */
export const useWayOrder = () =>
  [useSyncExternalStore(listen, read, () => usual), keep] as const;
