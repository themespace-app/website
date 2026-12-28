import { logos } from "@/lib/logos";

/** An app's own logo. */
export function AppLogo({ id }: { id: string }) {
  const { name, dark } = logos[id];
  return (
    <span className="app-logo" aria-hidden="true">
      {/* Small local files: nothing for an image service to improve. */}
      {/* eslint-disable-next-line @next/next/no-img-element */}
      <img src={`/logos/${name}`} alt="" loading="lazy" data-dark={dark} />
    </span>
  );
}
