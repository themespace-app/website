import { mix, rgb, type Resolved } from "../../../web/lib/theme";
import { groups, roles, type Shade } from "./draft";

/** How something was drawn. */
export type Use = "fill" | "line" | "text";
/** Where to look first, since a theme can use one colour for several things. */
const usual: Record<Use, string[]> = {
  fill: ["background", "surface", "elevated", "input", "accentFill", "accent", "selection", "hover"],
  line: ["border", "focus", "accent", "muted"],
  text: ["foreground", "muted", "accent"],
};
const all = groups.flatMap((group) => group.shades);
const named = (name: string) => all.filter((shade) => shade.name === name);
/** The colours a theme chooses, which come before the ones worked out from them. */
const chosen = roles.flatMap((role) => named(role.key));
/** When a colour was mixed or converted. */
const rounding = 3;
const same = (a: number[], b: number[], within = rounding) =>
  a.every((channel, i) => Math.abs(channel - b[i]) <= within);

/** The theme's colour that something was drawn in, if it's one of them. As in the Rust crate. */
export function shadeOf(colors: Resolved, drawn: number[], how: Use): Shade | undefined {
  const first = usual[how].flatMap(named);
  const list = [...first, ...chosen, ...all];
  const near = (within: number) =>
    list.find((shade) => same(rgb(colors[shade.name]), drawn, within));
  // Two of a theme's colours can be closer than rounding is.
  const found = near(0) ?? near(rounding);
  if (found || how !== "fill") return found;
  // Buttons and cards are the background with a little of the text in it.
  for (let step = 0; step <= 30; step++)
    if (same(rgb(mix(colors.background, colors.foreground, step / 100)), drawn)) return first[0];
}
