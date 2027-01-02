"use client";
import type { ReactNode } from "react";

/** A few choices of which one is on, all in view. */
export function Choice<V extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: V;
  options: [value: V, label: ReactNode][];
  onChange: (value: V) => void;
}) {
  return (
    <div className="choice" role="group" aria-label={label}>
      {options.map(([id, name]) => (
        <button
          key={id}
          aria-pressed={value === id}
          onClick={() => onChange(id)}
        >
          {name}
        </button>
      ))}
    </div>
  );
}
