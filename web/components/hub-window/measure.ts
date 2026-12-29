"use client";
import { useSyncExternalStore } from "react";

let pen: CanvasRenderingContext2D | null;
/** How wide text is in the hub, for what CSS can't line up. */
export function widthOf(text: string, size: number, bold = false) {
  pen ??= document.createElement("canvas").getContext("2d");
  pen!.font = `${bold ? 650 : 450} ${size}px Inter`;
  return pen!.measureText(text).width;
}
const heard = (changed: () => void) => {
  document.fonts.addEventListener("loadingdone", changed);
  return () => document.fonts.removeEventListener("loadingdone", changed);
};
/** Draws again when the font is here, as everything's width changes then. */
export const useMeasured = () =>
  useSyncExternalStore(
    heard,
    () => document.fonts.check("650 13px Inter"),
    () => false,
  );
