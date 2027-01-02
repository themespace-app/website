"use client";
import { Check, Copy } from "lucide-react";
import { useEffect, useState } from "react";
import { hasManagers, managers, withManager } from "@/lib/package-managers";
import { useManager } from "./use-manager";

/**
 * Something to paste, with a button that copies it. What adds a package has a tab
 * for each package manager.
 */
export function CopyCode({
  code: written,
  label,
  marked,
}: {
  code: string;
  label: string;
  /** Lines to point out, counted from 0. */
  marked?: number[];
}) {
  const tabs = hasManagers(written),
    [manager, pick] = useManager(),
    code = tabs ? withManager(written, manager) : written;
  const [state, setState] = useState<"" | "copied" | "failed">("");
  useEffect(() => {
    if (!state) return;
    const timer = setTimeout(() => setState(""), 2000);
    return () => clearTimeout(timer);
  }, [state]);
  return (
    <div className="copy-code" data-tabs={tabs || undefined}>
      {tabs && (
        <div className="copy-tabs" role="group" aria-label="Package manager">
          {managers.map((name) => (
            <button
              key={name}
              type="button"
              aria-pressed={name === manager}
              onClick={() => pick(name)}
            >
              {name}
            </button>
          ))}
        </div>
      )}
      <pre tabIndex={0} aria-label={label}>
        {/* Lines break between words, not at an address's hyphens. */}
        {marked?.length
          ? code
              .split("\n")
              .map((line, i) =>
                marked.includes(i) ? (
                  <mark key={i}>{line + "\n"}</mark>
                ) : (
                  line + "\n"
                ),
              )
          : code
              .split(/(\s+)/)
              .map((part, i) =>
                part.trim() ? <span key={i}>{part}</span> : part,
              )}
      </pre>
      <button
        type="button"
        className="icon-button"
        aria-label={`Copy ${label}`}
        title={state === "failed" ? "Select the text to copy it" : "Copy"}
        onClick={() =>
          navigator.clipboard.writeText(code).then(
            () => setState("copied"),
            () => setState("failed"),
          )
        }
      >
        {state === "copied" ? <Check size={16} /> : <Copy size={16} />}
      </button>
      <span className="sr-only" role="status">
        {state === "copied"
          ? "Copied"
          : state === "failed"
            ? "Couldn't copy. Select the text instead."
            : ""}
      </span>
    </div>
  );
}
