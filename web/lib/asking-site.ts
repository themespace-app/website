/** The site that asked for something, when it's one a theme can be sent to. */
export function askingSite(to: unknown) {
  try {
    const url = new URL(String(to));
    return /^https?:$/.test(url.protocol) && url.origin === to
      ? url.origin
      : null;
  } catch {
    return null;
  }
}
