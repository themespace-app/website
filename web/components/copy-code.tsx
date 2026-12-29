"use client";
import { Check, Copy } from "lucide-react";
import { useEffect, useState } from "react";

/** Something to paste, with a button that copies it. */
export function CopyCode({
  code,
  label,
  title,
}: {
  code: string;
  label: string;
  /** Where it goes, in a bar on top. */
  title?: string;
}) {
  const [state, setState] = useState<"" | "copied" | "failed">("");
  useEffect(() => {
    if (!state) return;
    const timer = setTimeout(() => setState(""), 2000);
    return () => clearTimeout(timer);
  }, [state]);
  return (
    <div className="copy-code" data-titled={!!title || undefined}>
      {title && <span className="copy-code-title">{title}</span>}
      <pre tabIndex={0} aria-label={label}>
        {/* Lines break between words, not at an address's hyphens. */}
        {code
          .split(/(\s+)/)
          .map((part, i) => (part.trim() ? <span key={i}>{part}</span> : part))}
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
