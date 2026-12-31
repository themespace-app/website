"use client";
import { useSyncExternalStore } from "react";
import { previewProfiles } from "@/lib/preview-targets";

const KEY = "themespace:last-app",
  first = "obsidian",
  heard = new Set<() => void>();
let last: string | undefined;

function read(): string {
  if (last) return last;
  try {
    const kept = localStorage.getItem(KEY);
    if (kept && Object.hasOwn(previewProfiles, kept)) last = kept;
  } catch {}
  return (last ??= first);
}
function pick(app: string) {
  last = app;
  try {
    localStorage.setItem(KEY, app);
  } catch {}
  heard.forEach((tell) => tell());
}
const listen = (tell: () => void) => {
  heard.add(tell);
  return () => void heard.delete(tell);
};
/** The app someone last looked at a theme in, on any page and the next time. */
export const useLastApp = () =>
  [useSyncExternalStore(listen, read, () => first), pick] as const;
