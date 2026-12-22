/** What the page drew, and in which of the theme's colours, from its elements and styles. */
import type { Resolved } from "../../../web/lib/theme";
import type { Shade } from "../core/draft";
import { shadeOf, type Use } from "../core/inspect";

export type Box = { left: number; top: number; right: number; bottom: number };
export type Thing = { box: Box; shade?: Shade };
/** On a line, `hole` is where it stops being on it. */
type Painted = Thing & { hole?: Box };

/** How near a line or a word has to be to the pointer. */
const near = 3;
/** Less of a colour than this isn't what anyone is pointing at. */
const faint = 12 / 255;
/** An icon is one thing, and a drawing is many. */
const iconSize = 48;
const shapes = "path,circle,rect,line,polyline,polygon,ellipse,text";
/** Their pixels are their own. */
const pictures = "img,video,canvas,iframe,object,embed,.tsp-picture,.tsp-wireframe";

const grow = (b: Box, by: number): Box => ({
  left: b.left - by,
  top: b.top - by,
  right: b.right + by,
  bottom: b.bottom + by,
});
const meet = (a: Box, b: Box): Box => ({
  left: Math.max(a.left, b.left),
  top: Math.max(a.top, b.top),
  right: Math.min(a.right, b.right),
  bottom: Math.min(a.bottom, b.bottom),
});
const isEmpty = (b: Box) => b.right <= b.left || b.bottom <= b.top;
const holds = (b: Box, x: number, y: number) =>
  x >= b.left && x < b.right && y >= b.top && y < b.bottom;
const boxOf = ({ left, top, right, bottom }: DOMRect): Box => ({ left, top, right, bottom });

let pen: CanvasRenderingContext2D | null | undefined;
const mixed = new Map<string, number[]>();
/** The pixel that colours leave when each is painted over the last, whatever CSS calls them. */
function paint(...colors: string[]): number[] {
  const key = colors.join("|");
  let pixel = mixed.get(key);
  if (!pixel) {
    pen ??= Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext(
      "2d",
      { willReadFrequently: true },
    );
    if (!pen) return [-99, -99, -99];
    for (const color of ["#fff", ...colors]) {
      pen.fillStyle = color;
      pen.fillRect(0, 0, 1, 1);
    }
    pixel = [...pen.getImageData(0, 0, 1, 1).data.slice(0, 3)];
    if (mixed.size > 2000) mixed.clear();
    mixed.set(key, pixel);
  }
  return pixel;
}
// Computed colours are `rgba(1, 2, 3, 0.5)` or, for the newer kinds, `oklab(1 2 3 / 0.5)`.
const seeThrough = /^(rgb)a(\(.*),\s*([\d.e-]+)\)$|\s*\/\s*([\d.e-]+)\)$/;
const alphaOf = (color: string) => {
  const found = color.match(seeThrough);
  return found ? Number(found[3] ?? found[4]) : 1;
};
const solid = (color: string) => color.replace(seeThrough, "$1$2)");

export class Drawn {
  private clips = new Map<Element | null, Box>();
  private styles = new Map<Element, CSSStyleDeclaration>();
  private shades = new Map<string, Shade | undefined>();
  private view: Box = { left: 0, top: 0, right: innerWidth, bottom: innerHeight };
  constructor(
    private colors: Resolved,
    /** The editor's own layer. */
    private ours: Element | null,
  ) {}

  /** The topmost thing here, and which of the theme's colours it's in. */
  under(x: number, y: number): Thing | undefined {
    const here = document
      .elementsFromPoint(x, y)
      .filter((el) => !this.ours?.contains(el) && el.checkVisibility({ opacityProperty: true }));
    // The body's background fills the window, even where the body doesn't reach.
    if (!here.includes(document.body)) here.splice(-1, 0, document.body);
    for (const el of here)
      for (const { hole, ...thing } of this.painted(el))
        if (holds(thing.box, x, y) && !(hole && holds(hole, x, y))) return thing;
  }

  /** Everything in view that's in this colour. */
  uses({ name }: Shade): Box[] {
    const found = new Map<string, Box>();
    const walk = (el: Element) => {
      if (el === this.ours) return;
      const { display, visibility } = this.style(el);
      if (display === "none") return;
      if (display !== "contents" && !el.checkVisibility({ opacityProperty: true })) return;
      if (visibility === "visible")
        for (const { box, shade } of this.painted(el))
          if (shade?.name === name)
            found.set([box.left, box.top, box.right, box.bottom].map(Math.round).join(), box);
      if (el.matches(pictures) || this.isIcon(el)) return;
      for (const child of el.children) walk(child);
    };
    walk(document.documentElement);
    return [...found.values()];
  }

  private style(el: Element) {
    let style = this.styles.get(el);
    if (!style) this.styles.set(el, (style = getComputedStyle(el)));
    return style;
  }

  /** The part of the window an element can be seen in. */
  private clip(el: Element | null): Box {
    if (!el) return this.view;
    let clip = this.clips.get(el);
    if (!clip) {
      const parent = el.parentElement;
      clip = this.style(el).position === "fixed" ? this.view : this.clip(parent);
      // What the page's own two elements do with overflow, the window does.
      const page = !parent || parent === document.documentElement || parent === document.body;
      if (!page && this.hides(parent) && this.style(el).position !== "fixed")
        clip = meet(clip, boxOf(parent.getBoundingClientRect()));
      this.clips.set(el, clip);
    }
    return clip;
  }

  private hides(el: Element) {
    const { overflowX, overflowY } = this.style(el);
    return overflowX !== "visible" || overflowY !== "visible";
  }

  private isIcon(el: Element) {
    if (!(el instanceof SVGSVGElement)) return false;
    const { width, height } = el.getBoundingClientRect();
    return Math.max(width, height) <= iconSize;
  }

  /** The colour behind what's in an element. */
  private behind(el: Element | null): string[] {
    const colors: string[] = [];
    for (; el; el = el.parentElement) {
      const color = this.style(el).backgroundColor;
      if (alphaOf(color) > 0) colors.unshift(color);
      if (alphaOf(color) === 1) break;
    }
    return colors;
  }

  private shade(el: Element, color: string, how: Use): Shade | undefined {
    const alpha = alphaOf(color),
      over = alpha < 1 && how === "fill" ? this.behind(el.parentElement) : [];
    const key = [how, color, ...over].join("|");
    if (this.shades.has(key)) return this.shades.get(key);
    let shade = shadeOf(this.colors, paint(solid(color)), how);
    // A little of the text's colour over something is that thing, tinted.
    if (over.length && (!shade || shade.name === "foreground"))
      shade = shadeOf(this.colors, paint(...over, color), how);
    this.shades.set(key, shade);
    return shade;
  }

  /** What an element itself paints, the topmost first. */
  private *painted(el: Element): Generator<Painted> {
    const style = this.style(el);
    if (style.display === "none" || style.display === "contents") return;
    const clip = this.clip(el),
      box = boxOf(el.getBoundingClientRect()),
      inside = meet(box, clip);
    // The body fills the window's background, however short it is.
    const seen = el === document.body ? this.view : inside;
    if (el.matches(pictures)) {
      if (!isEmpty(seen)) yield { box: seen };
      return;
    }
    const inked = ({ stroke, fill }: CSSStyleDeclaration) => (stroke !== "none" ? stroke : fill);
    if (this.isIcon(el)) {
      const shape = el.querySelector(shapes);
      const color = shape ? inked(this.style(shape)) : "none";
      if (!isEmpty(seen) && /\(/.test(color))
        yield { box: seen, shade: this.shade(el, color, "text") };
      return;
    }
    if (el instanceof SVGElement && !(el instanceof SVGSVGElement)) {
      const color = el.matches(shapes) ? inked(style) : "none";
      if (!isEmpty(seen) && /\(/.test(color) && alphaOf(color) > faint)
        yield { box: seen, shade: this.shade(el, color, "text") };
      return;
    }

    if (alphaOf(style.color) > faint)
      for (const child of el.childNodes) {
        if (child.nodeType !== Node.TEXT_NODE || !child.nodeValue?.trim()) continue;
        const range = document.createRange();
        range.selectNodeContents(child);
        for (const line of range.getClientRects()) {
          const seen = meet(boxOf(line), this.hides(el) ? inside : clip);
          // An outline this close would cover the edges of words.
          if (!isEmpty(seen))
            yield { box: grow(seen, near), shade: this.shade(el, style.color, "text") };
        }
      }
    if (isEmpty(seen)) return;
    if (el instanceof HTMLInputElement && style.appearance !== "none")
      if (/^(checkbox|radio|range|color|file)$/.test(el.type)) {
        const accent = style.accentColor;
        yield { box: seen, ...(accent !== "auto" && { shade: this.shade(el, accent, "fill") }) };
      }

    const sides = (["Top", "Right", "Bottom", "Left"] as const)
      .map((side) => ({
        side,
        wide: parseFloat(style[`border${side}Width`]),
        color: style[`border${side}Color`],
      }))
      .filter(({ wide, color }) => wide > 0 && alphaOf(color) > faint);
    if (sides.length === 4 && sides.every((s) => s.color === sides[0].color))
      yield {
        box: seen,
        hole: grow(box, -near),
        shade: this.shade(el, sides[0].color, "line"),
      };
    else
      for (const { side, wide, color } of sides) {
        const strip = { ...box };
        if (side === "Top") strip.bottom = box.top + wide;
        if (side === "Bottom") strip.top = box.bottom - wide;
        if (side === "Left") strip.right = box.left + wide;
        if (side === "Right") strip.left = box.right - wide;
        const seen = meet(strip, clip);
        if (!isEmpty(seen)) yield { box: grow(seen, near), shade: this.shade(el, color, "line") };
      }

    if (style.backgroundImage !== "none") yield { box: seen };
    if (alphaOf(style.backgroundColor) > faint) {
      const whole = el === document.documentElement || el === document.body;
      const isLine = Math.min(box.right - box.left, box.bottom - box.top) <= 2;
      yield {
        box: whole ? this.view : isLine ? grow(seen, near) : seen,
        shade: this.shade(el, style.backgroundColor, isLine ? "line" : "fill"),
      };
    }
  }
}
