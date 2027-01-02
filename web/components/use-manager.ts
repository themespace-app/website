"use client";
import { useSyncExternalStore } from "react";
import { managers, type Manager } from "@/lib/package-managers";

const KEY = "themespace:package-manager",
  heard = new Set<() => void>();
let picked: Manager | undefined;

function read(): Manager {
  if (picked) return picked;
  try {
    const kept = localStorage.getItem(KEY);
    picked = managers.find((one) => one === kept);
  } catch {}
  return (picked ??= "npm");
}
function pick(manager: Manager) {
  picked = manager;
  try {
    localStorage.setItem(KEY, manager);
  } catch {}
  heard.forEach((tell) => tell());
}
const listen = (tell: () => void) => {
  heard.add(tell);
  return () => void heard.delete(tell);
};
/** The one someone uses, the same in every step, and the next time they're here. */
export const useManager = () =>
  [useSyncExternalStore(listen, read, () => "npm" as Manager), pick] as const;
