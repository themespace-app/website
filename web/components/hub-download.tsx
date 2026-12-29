"use client";
import { Download } from "lucide-react";
import { github, hubReleased } from "@/lib/apps";
import type { System } from "@/lib/system";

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
