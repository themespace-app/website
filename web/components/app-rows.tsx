import { ArrowRight } from "lucide-react";
import type { App } from "@/lib/apps";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";

type Go = (view: View, id?: string) => void;

/** Apps in two rows that slide by, on the front page and the hub's. */
export function AppRows({
  name,
  apps,
  onAll,
  go,
}: {
  name: string;
  apps: App[];
  onAll: () => void;
  go: Go;
}) {
  const half = Math.ceil(apps.length / 2);
  return (
    <section className="hub-reach" aria-label={name}>
      <div>
        <h2>{name}</h2>
        <button className="text-button" onClick={onAll}>
          See them all
          <ArrowRight size={14} aria-hidden="true" />
        </button>
      </div>
      <Slide apps={apps.slice(0, half)} go={go} />
      <Slide apps={apps.slice(half)} go={go} back />
    </section>
  );
}

/** A row of apps that slides by, and stops for a mouse or the keyboard. */
function Slide({ apps, go, back }: { apps: App[]; go: Go; back?: boolean }) {
  const row = (copy: boolean) => (
    <ul aria-hidden={copy || undefined} inert={copy}>
      {apps.map((app) => (
        <li key={app.id}>
          <button onClick={() => go("apps", app.id)}>
            <AppLogo id={app.id} />
            {app.name}
          </button>
        </li>
      ))}
    </ul>
  );
  return (
    <div className="hub-slide" data-back={back}>
      <div>
        {row(false)}
        {row(true)}
      </div>
    </div>
  );
}
