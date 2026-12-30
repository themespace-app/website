import { presets, type Theme } from "@core/theme";

/** Someone the preview's panel asks to sign in, for the pretend browser to show. */
export type SignInAsked = {
  code: string;
  /** Answers what the approval page asks the server. */
  ask: typeof fetch;
};
/** The event on the panel's frame that carries one, or nothing to close it. */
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
  { from: "kanagawa", name: "Late shift", code: "TKNWXRHC" },
  { from: "everforest", name: "Allotment", code: "TKNWXRHD" },
];
const theirs = (from: string, name: string): Theme => ({
  ...presets.find((t) => t.id === from)!,
  id: name.toLowerCase().replace(" ", "-"),
  name,
  author: pretendName,
});

/**
 * Plays ThemeSpace's side of signing in, with a made-up account, so the preview's panel
 * can do all of it without an account or a sign-in being made. Everything else a panel
 * asks goes to this site, without the made-up sign-in.
 */
export function pretend(
  /** Shows the approval page, or closes it. */
  show: (asked?: SignInAsked) => void,
  onSignedIn: () => void,
) {
  const real = window.fetch;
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
      items: saved.map(({ from, name, code }) => ({
        kind: "theme",
        item: theirs(from, name),
        sharing: { code, access: "private" },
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
  return {
    /** Opens an address of the panel's: the approval page here, the rest in a tab. */
    openPage(address: string) {
      const { pathname, search, hash } = new URL(address);
      if (pathname === "/device") show({ code, ask });
      else window.open(pathname + search + hash, "_blank", "noopener");
    },
    stop() {
      show();
      window.fetch = real;
    },
  };
}
