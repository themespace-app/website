"use client";
import { useCallback, useEffect, useRef, useState } from "react";
import { isKept } from "@/lib/favorites";

const GUEST_KEY = "themespace:favorites";
function readGuest(): string[] {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(GUEST_KEY) ?? "[]");
    return Array.isArray(kept)
      ? kept.filter((one): one is string => typeof one === "string")
      : [];
  } catch {
    return [];
  }
}
const writeGuest = (list: string[]) =>
  localStorage.setItem(GUEST_KEY, JSON.stringify(list));
/** Whether this browser keeps anything. Some don't, in private windows. */
function canStore() {
  try {
    localStorage.setItem("themespace:check", "1");
    localStorage.removeItem("themespace:check");
    return true;
  } catch {
    return false;
  }
}
async function send(owner: string, favorite: string, isOn: boolean) {
  const response = await fetch(`/api/favorites/${favorite}`, {
    method: isOn ? "PUT" : "DELETE",
    headers: { "X-ThemeSpace-Owner": owner },
  });
  if (response.ok) return;
  const { error } = (await response.json().catch(() => ({}))) as {
    error?: string;
  };
  throw new Error(error || "Please try again.");
}

/**
 * Starred themes, the last first: in the account when signed in, else in this
 * browser. What was starred before signing in moves to the account.
 */
export function useFavorites(userId: string | undefined, ready: boolean) {
  const [favorites, setFavorites] = useState<string[]>([]),
    [canKeep, setCanKeep] = useState(true),
    // A star that's on its way is worth more than a list from before it.
    changes = useRef(0);
  const refresh = useCallback(async () => {
    if (!ready) return;
    if (!userId) {
      setCanKeep(canStore());
      setFavorites(readGuest());
      return;
    }
    try {
      const before = readGuest();
      // The oldest first, so they keep their order.
      for (const one of before.filter(isKept).toReversed())
        await send(userId, one, true);
      if (before.some(isKept)) writeGuest(before.filter((one) => !isKept(one)));
      const at = changes.current;
      const response = await fetch("/api/favorites", { cache: "no-store" });
      if (!response.ok) return;
      const data = (await response.json()) as { favorites: string[] };
      if (at === changes.current) setFavorites(data.favorites);
    } catch {
      // The ones shown stay, and the next look at the page tries again.
    }
  }, [userId, ready]);
  useEffect(() => {
    // External storage is the source of truth; pick up stars from elsewhere.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void refresh();
    const onFocus = () => void refresh();
    window.addEventListener("focus", onFocus);
    return () => window.removeEventListener("focus", onFocus);
  }, [refresh]);
  /** Stars a theme, or takes its star. It shows at once, and goes back if it fails. */
  const toggle = async (favorite: string) => {
    const isOn = !favorites.includes(favorite);
    const set = (on: boolean) =>
      setFavorites((all) => [
        ...(on ? [favorite] : []),
        ...all.filter((one) => one !== favorite),
      ]);
    changes.current++;
    set(isOn);
    try {
      if (userId) await send(userId, favorite, isOn);
      else {
        const rest = readGuest().filter((one) => one !== favorite);
        writeGuest(isOn ? [favorite, ...rest] : rest);
      }
    } catch (error) {
      set(!isOn);
      throw error;
    } finally {
      changes.current++;
    }
  };
  return { favorites, canKeep, toggle };
}
