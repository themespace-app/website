"use client";
import { isGroup, pairName, pieceOf, title } from "@/lib/hub-demo";
import { ownLook } from "@/lib/hub-themes";
import { Icon } from "./icons";
import { Key, useRoom, Scroll } from "./parts";

const choices = [
  ["system", "Same as this computer"],
  ["light", "Light"],
  ["dark", "Dark"],
] as const;

export function Settings() {
  const { hub, act } = useRoom();
  const itself = pieceOf(hub.pieces, "hub")!,
    pair = itself.wears;
  const own = !pair || (pair.light === ownLook.id && pair.dark === ownLook.id);
  return (
    <Scroll className="hb-you">
      <h2>Settings</h2>
      <section style={{ marginTop: 20 }}>
        <h3>Light or dark</h3>
        <p>Only for the hub. Each app chooses for itself.</p>
        <div className="hb-radios" role="radiogroup" aria-label="Light or dark">
          {choices.map(([mode, name]) => (
            <label key={mode}>
              <input
                type="radio"
                name="hub-mode"
                checked={hub.mode === mode}
                onChange={() => act({ do: "mode", mode })}
              />
              {name}
            </label>
          ))}
        </div>
      </section>
      {!own && (
        <section style={{ marginTop: 12 }}>
          <h3>The hub&apos;s theme</h3>
          {isGroup(itself) ? (
            <p>
              The same as its group, {title(itself)}. To give it its own colors,
              take it out on the Board first.
            </p>
          ) : (
            <>
              <p>{pairName(pair)}</p>
              <button
                type="button"
                className="hb-button"
                onClick={() => act({ do: "own look" })}
              >
                Use the hub&apos;s own colors
              </button>
            </>
          )}
        </section>
      )}
    </Scroll>
  );
}

export function Account() {
  const { act, covered } = useRoom();
  return (
    <Scroll className="hb-you hb-account">
      <header>
        <span className="hb-portrait">
          <Icon of="person" />
        </span>
        <div>
          <h2>You&apos;re not signed in</h2>
          <p>
            The hub works without an account. Your themes stay on this computer.
          </p>
        </div>
      </header>
      <section className="on-card">
        <h3>Signing in</h3>
        <ul>
          <li>
            Brings the themes in your account to this computer, and to every app
            that shares its themes with the hub.
          </li>
          <li>
            Saves the themes from those apps to your account. Only you can see
            them, until you publish one on ThemeSpace.
          </li>
          <li>Never deletes a theme, here or online.</li>
        </ul>
        <Key
          kind="accent"
          text="Sign in with your browser"
          onClick={() =>
            act({ do: "say", text: "Signing in works in the real hub." })
          }
        />
      </section>
      <h3 className="hb-you-files">Your themes as files</h3>
      <section>
        <h4>Export your themes</h4>
        <p>Themes you make or add in an app can be saved to a file here.</p>
      </section>
      <section className="on-card hb-you-import">
        <div>
          <h4>Import themes</h4>
          <p>Adds the themes in a ThemeSpace file.</p>
        </div>
        <Key
          text="Import…"
          name="Import themes"
          onClick={() =>
            act({ do: "say", text: "Importing works in the real hub." })
          }
        />
      </section>
      <div style={{ height: 70 + covered }} />
    </Scroll>
  );
}
