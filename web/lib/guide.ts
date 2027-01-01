/** "Terminal" is where to run it; anything else is a file to add it to. */
export const where = (text: string) =>
  text.startsWith("Terminal")
    ? `Run in a terminal${text.slice(8)}`
    : text === "Claude Code"
      ? "Run in Claude Code"
      : `Add to ${text}`;
/** A target's own steps are plain text: folders and addresses in it are code. */
export const marked = (text: string) =>
  text.replace(
    /(?:~\/|\$[({A-Z]|about:|chrome:\/\/)[^\s,]*(?:\)\/[^\s,]*)?/g,
    (found) => {
      const [, code, rest] = /^(.*?)([.)]*)$/.exec(found)!;
      return `\`${code}\`${rest}`;
    },
  );
