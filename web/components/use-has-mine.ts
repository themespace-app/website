"use client";
import { useEffect, useSyncExternalStore } from "react";

const KEY = "themespace:has-mine";
const read = () => {
  try {
    return localStorage.getItem(KEY) === "yes";
  } catch {
    return false;
  }
};
/**
 * Whether Mine has a reason to be there. Until it's known who is here, it's as it
 * was the last time, so the tab doesn't come in after the others.
 */
export function useHasMine(now: boolean, known: boolean) {
  const last = useSyncExternalStore(
    () => () => {},
    read,
    () => false,
  );
  useEffect(() => {
    if (!known) return;
    try {
      if (now) localStorage.setItem(KEY, "yes");
      else localStorage.removeItem(KEY);
    } catch {}
  }, [now, known]);
  return known ? now : last;
}
