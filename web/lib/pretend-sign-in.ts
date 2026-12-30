import type { SentTheme } from "@/components/send-account";
import { presets, type Theme } from "@core/theme";

/** Someone the preview's panel asks to sign in, for the pretend browser to show. */
export type SignInAsked = {
  code: string;
  /** Answers what the approval page asks the server. */
  ask: typeof fetch;
};
/** What a website's panel asks for in a window of ThemeSpace's, for the pretend browser to show. */
export type SendAsked = {
  /** Everything they saved, or just the theme with this code, when they have it. */
  themes: SentTheme[];
  code?: string;
  decide: (send: boolean) => void;
};
/** The event on the panel's frame that carries either, or nothing to close it. */
export const signInAsked = "themespace:sign-in";
/** Where a real app would go. The preview never sends anything there. */
export const pretendServer = "https://themespace.app";
export const pretendName = "Alex";
/** How long the approval page says it worked before it closes, in milliseconds. */
export const approvedFor = 1600;

const app = "Notebook",
  code = "TKNWXRHB";
/** What that account has saved: two shipped themes under names of their own. */
const saved: { from: string; name: string; code: string }[] = [
  { from: "tokyo-night", name: "Late shift", code: "TKNWXRHC" },
  { from: "everforest", name: "Allotment", code: "TKNWXRHD" },
];
const theirs = (from: string, name: string): Theme => ({
  ...presets.find((t) => t.id === from)!,
  id: name.toLowerCase().replace(" ", "-"),
  name,
  author: pretendName,
});
const library: SentTheme[] = saved.map(({ from, name, code }) => ({
  theme: theirs(from, name),
  code,
  access: "private",
}));

/**
 * Plays ThemeSpace's side of signing in, with a made-up account, so the preview's panel
 * can do all of it without an account or a sign-in being made. Everything else a panel
 * asks goes to this site, without the made-up sign-in.
 */
export function pretend(
  /** Shows the approval page, or closes it. */
  show: (asked?: SignInAsked | SendAsked) => void,
  onSignedIn: () => void,
) {
  const real = window.fetch,
    realOpen = window.open;
  let decided = Promise.withResolvers<boolean>();
  const answers: Record<string, (init?: RequestInit) => unknown> = {
    "/api/auth/device/code": () => {
      decided = Promise.withResolvers<boolean>();
      return {
        device_code: "pretend",
        user_code: code,
        verification_uri_complete: `${pretendServer}/device?user_code=${code}`,
        interval: 0,
        expires_in: 1800,
      };
    },
    // Answers when someone does, not every few seconds.
    "/api/auth/device/token": (init) =>
      new Promise((resolve, reject) => {
        const { signal } = init!;
        const stop = () => {
          // It also gives up waiting now and then, and asks again.
          if (signal!.reason?.name !== "TimeoutError") show();
          reject(signal!.reason);
        };
        if (signal!.aborted) return stop();
        signal!.addEventListener("abort", stop);
        void decided.promise.then((yes) => {
          resolve(
            yes ? { access_token: "pretend" } : { error: "access_denied" },
          );
          if (yes) onSignedIn();
        });
      }),
    "/api/session": () => ({ user: { displayName: pretendName } }),
    "/api/library": () => ({
      items: library.map(({ theme, code, access }) => ({
        kind: "theme",
        item: theme,
        sharing: { code, access },
      })),
    }),
  };
  window.fetch = async (input, init) => {
    const { origin, pathname, search } = new URL(
      input instanceof Request ? input.url : input,
      location.href,
    );
    if (origin !== pretendServer) return real(input, init);
    if (pathname in answers)
      return Response.json(await answers[pathname](init));
    return real(pathname + search, {
      credentials: "omit",
      signal: init?.signal,
    });
  };
  /** What the approval page asks: whose code it is, then what was decided. */
  const ask: typeof fetch = async (input) => {
    const [, action] = /device\/(approve|deny)$/.exec(String(input)) ?? [];
    if (action) decided.resolve(action === "approve");
    return Response.json({
      status: "pending",
      client_id: "themespace-panel",
      scope: app,
    });
  };
  /**
   * A website's panel opens a window and waits for what it sends. An empty frame stands in
   * for it, so the panel checks who sent it as it always does.
   */
  function openWindow(code?: string) {
    const frame = document.createElement("iframe");
    frame.hidden = true;
    document.body.appendChild(frame);
    const opened = frame.contentWindow!,
      themes = library.filter((one) => !code || one.code === code);
    opened.close = () => {
      frame.remove();
      show();
    };
    show({
      themes,
      code,
      decide(send) {
        if (send)
          window.dispatchEvent(
            new MessageEvent("message", {
              source: opened,
              origin: pretendServer,
              data: code
                ? { type: "themespace:theme", ...themes[0] }
                : { type: "themespace:account", name: pretendName, themes },
            }),
          );
        opened.close();
        if (send && !code) onSignedIn();
      },
    });
    return opened;
  }
  window.open = (address, ...rest) => {
    const { origin, pathname, search, hash } = new URL(
      address ?? "",
      location.href,
    );
    if (origin !== pretendServer) return realOpen(address, ...rest);
    const [, code] = /^\/open(?:\/(\w+))?$/.exec(pathname) ?? [];
    return code || pathname === "/open"
      ? openWindow(code)
      : realOpen(pathname + search + hash, ...rest);
  };
  return {
    /** Opens an address of the panel's: the approval page here, the rest in a tab. */
    openPage(address: string) {
      if (new URL(address).pathname === "/device") show({ code, ask });
      else window.open(address, "_blank", "noopener");
    },
    stop() {
      show();
      window.fetch = real;
      window.open = realOpen;
    },
  };
}
