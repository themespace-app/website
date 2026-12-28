import { Braces, Globe2, Monitor } from "lucide-react";
import type { CSSProperties } from "react";
import { logos } from "@/lib/logos";

const drawn: Record<string, typeof Globe2> = {
  websites: Globe2,
  tokens: Braces,
  xresources: Monitor,
};
/** An app's own logo. One-color logos take the color of the text around them. */
export function AppLogo({ id, name }: { id: string; name: string }) {
  const file = logos[id],
    Icon = drawn[id];
  return (
    <span className="app-logo" aria-hidden="true">
      {file ? (
        file.plain ? (
          <i
            style={{ "--logo": `url("/logos/${file.name}")` } as CSSProperties}
          />
        ) : (
          // Small local files: nothing for an image service to improve.
          // eslint-disable-next-line @next/next/no-img-element
          <img
            src={`/logos/${file.name}`}
            alt=""
            loading="lazy"
            data-dark={file.dark}
          />
        )
      ) : Icon ? (
        <Icon size={18} strokeWidth={1.5} />
      ) : (
        <b>{name[0].toUpperCase()}</b>
      )}
    </span>
  );
}
