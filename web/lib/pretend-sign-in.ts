import { presets, type Theme } from "@core/theme";

/** Someone the preview's panel asks to sign in, for the pretend browser to show. */
export type SignInAsked = {
  code: string;
  /** Answers what the approval page asks the server. */
  ask: typeof fetch;
};
/** The event on the panel's frame that carries it. */
export const signInAsked = "themespace:sign-in";
/** Where a real app would go. The preview never sends anything there. */
export const pretendServer = "https://themespace.app";
export const pretendName = "Alex";

const app = "Notebook",
  code = "TKNWXRHB",
  token = "pretend";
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

/**
 * Plays ThemeSpace's side of signing in, with a made-up account, so the preview's panel
 * can do all of it without an account or a sign-in being made. The panel itself isn't
 * changed, and does what it does in an app. Everything else it asks goes to this site.
 */
export function pretend(
  /** Shows the approval page. */
  show: (asked: SignInAsked) => void,
) {
  let decided: "approve" | "deny" | undefined;
  /** What ThemeSpace would answer, or nothing for what isn't about the account. */
  const answer = (
    path: string,
  ): { status: number; body: object } | undefined => {
    const ok = (body: object) => ({ status: 200, body });
    switch (path) {
      case "/api/auth/device/code":
        decided = undefined;
        return ok({
          device_code: token,
          user_code: code,
          verification_uri_complete: `${pretendServer}/device?user_code=${code}`,
          interval: 0.5,
          expires_in: 1800,
        });
      case "/api/auth/device/token":
        if (decided === "approve") return ok({ access_token: token });
        return {
          status: 400,
          body: {
            error: decided ? "access_denied" : "authorization_pending",
          },
        };
      case "/api/session":
        return ok({ user: { displayName: pretendName } });
      case "/api/library":
        return ok({
          items: saved.map(({ from, name, code }) => ({
            kind: "theme",
            item: theirs(from, name),
            sharing: { code, access: "private" },
          })),
        });
    }
  };
  const place = (address: string | URL) => new URL(address, location.href);
  /** What the approval page asks: whose code it is, then what was decided. */
  const ask: typeof fetch = async (input) => {
    const [, action] = /device\/(approve|deny)$/.exec(String(input)) ?? [];
    if (action) decided = action as typeof decided;
    return Response.json({
      status: "pending",
      client_id: "themespace-panel",
      scope: app,
    });
  };

  const realFetch = window.fetch;
  window.fetch = async (input, init) => {
    const { origin, pathname, search } = place(
      input instanceof Request ? input.url : input,
    );
    if (origin !== pretendServer) return realFetch(input, init);
    const answered = answer(pathname);
    if (answered)
      return Response.json(answered.body, { status: answered.status });
    return realFetch(pathname + search, {
      credentials: "omit",
      signal: init?.signal,
    });
  };
  // The egui and GPUI panels ask with this one.
  const RealRequest = window.XMLHttpRequest;
  window.XMLHttpRequest = class extends RealRequest {
    #answered: ReturnType<typeof answer>;
    open(method: string, address: string | URL, async = true) {
      const { origin, pathname, search } = place(address);
      if (origin !== pretendServer) return super.open(method, address, async);
      this.#answered = answer(pathname);
      super.open(method, pathname + search, async);
    }
    setRequestHeader(name: string, value: string) {
      // The made-up sign-in is nobody's here.
      if (name !== "Authorization") super.setRequestHeader(name, value);
    }
    send(body?: XMLHttpRequestBodyInit | null) {
      if (!this.#answered) super.send(body);
    }
    get status() {
      return this.#answered?.status ?? super.status;
    }
    get responseText() {
      return this.#answered
        ? JSON.stringify(this.#answered.body)
        : super.responseText;
    }
  };
  const realOpen = window.open;
  window.open = (address, ...rest) => {
    const { origin, pathname, search, hash } = place(address ?? "");
    if (origin !== pretendServer) return realOpen(address, ...rest);
    if (pathname !== "/device")
      return realOpen(pathname + search + hash, ...rest);
    show({ code, ask });
    return null;
  };
  return () => {
    window.fetch = realFetch;
    window.XMLHttpRequest = RealRequest;
    window.open = realOpen;
  };
}
