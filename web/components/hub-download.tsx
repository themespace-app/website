"use client";
import { Download } from "lucide-react";
import { useSyncExternalStore } from "react";
import { github, hubReleased } from "@/lib/apps";

export type System = "Linux" | "macOS" | "Windows";
const read = (): System => {
  const agent = navigator.userAgent;
  return /Windows/.test(agent)
    ? "Windows"
    : /Mac/.test(agent)
      ? "macOS"
      : "Linux";
};
const never = () => () => {};
/** The computer this page is open on. */
export const useSystem = () =>
  useSyncExternalStore(never, read, (): System => "Linux");

/** The one way to the hub's download, wherever it's offered. */
export function HubDownload({
  system,
  named,
}: {
  system: System;
  /** Says which system it's for. */
  named?: boolean;
}) {
  if (!hubReleased)
    return (
      <span className="hub-download-soon">
        {named ? `Coming soon for ${system}` : "Soon"}
      </span>
    );
  return (
    <a
      className="primary-button"
      href={`${github}hub/releases/latest`}
      target="_blank"
      rel="noopener noreferrer"
      aria-label={`Download the hub for ${system}`}
    >
      <Download size={14} aria-hidden="true" />
      {named ? `Download for ${system}` : "Download"}
    </a>
  );
}
