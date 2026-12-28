"use client";
import { Moon, Sun } from "lucide-react";
import { siteAppearance } from "@/lib/preferences";
import { useSitePreferences } from "./site-preferences";

/** Switches the site between light and dark. Settings can follow the computer again. */
export function ModeButton() {
  const { settings, update, ready } = useSitePreferences();
  if (!ready) return <span className="icon-button" />;
  const dark =
    siteAppearance(
      settings,
      matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light",
    ) === "dark";
  const label = dark ? "Switch to light" : "Switch to dark";
  return (
    <button
      className="icon-button"
      aria-label={label}
      title={label}
      onClick={() => update({ appearance: dark ? "light" : "dark" })}
    >
      {dark ? <Moon size={17} /> : <Sun size={17} />}
    </button>
  );
}
