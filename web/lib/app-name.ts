/**
 * What to call an app that signs in with a code. Apps name themselves in the
 * request's `scope`, so it's cleaned here and is never proof of who's asking.
 */
export function appName(client?: string | null, given?: string | null) {
  if (client === "themespace-cli") return "The themespace command";
  const name = (given ?? "")
    // Nothing invisible, or that reorders the text around it.
    .replace(/[\p{C}\p{Z}\s]+/gu, " ")
    .trim();
  return [...name].slice(0, 60).join("").trim() || "An app";
}
