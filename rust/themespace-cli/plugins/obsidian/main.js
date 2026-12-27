// ThemeSpace in Obsidian. Its side bar lists the themes, and picking one changes every
// app in the group. The ThemeSpace hub writes this file.
const { ItemView, Notice, Plugin, SearchComponent, setIcon } = require("obsidian");
const { execFile } = require("child_process");

const PROGRAM = "@PROGRAM@";
const VIEW = "themespace";
const SWATCHES = ["background", "surface", "muted", "accent", "syntaxString", "syntaxKeyword", "syntaxNumber"];

/** What the hub's program says, or nothing once it said what's wrong. */
const ask = (...args) =>
  new Promise((done) =>
    execFile(PROGRAM, ["pick", "--app", "obsidian", ...args], { maxBuffer: 1 << 26 }, (error, out, wrong) => {
      if (!error) return done(out);
      const isGone = error.code === "ENOENT";
      new Notice(`ThemeSpace: ${isGone ? `the hub's program isn't at ${PROGRAM} any more.` : wrong.trim()}`);
      done();
    }),
  );

class Themes extends ItemView {
  getViewType() {
    return VIEW;
  }
  getDisplayText() {
    return "ThemeSpace";
  }
  getIcon() {
    return "palette";
  }

  async onOpen() {
    this.contentEl.empty();
    this.find = new SearchComponent(this.contentEl).setPlaceholder("Find a theme").onChange(() => this.show());
    this.find.containerEl.style.margin = "0 0 8px";
    this.find.inputEl.addEventListener("keydown", (event) => {
      if (event.key === "Enter" && !event.isComposing) this.list.querySelector("[role=button]")?.click();
    });
    this.others = this.contentEl.createDiv({ cls: "setting-item-description" });
    this.others.style.margin = "0 0 8px";
    this.list = this.contentEl.createDiv();
    // The hub, or another app in the group, changed it.
    this.registerEvent(this.app.workspace.on("css-change", () => this.load_()));
    await this.load_();
  }

  async load_() {
    const text = await ask("--json");
    if (!text) return;
    this.every = JSON.parse(text);
    this.show();
  }

  show() {
    if (!this.every) return;
    const { themes, others, light, dark } = this.every;
    this.others.setText(others.length ? `Themes here also change ${others.join(", ")}` : "");
    this.others.toggle(others.length > 0);
    this.list.empty();
    const words = this.find.getValue().toLowerCase();
    const found = themes.filter((theme) => theme.name.toLowerCase().includes(words));
    for (const theme of found) {
      const row = this.list.createDiv({ cls: "tree-item-self is-clickable", attr: { role: "button", tabindex: "0" } });
      row.style.cssText = "align-items: center; gap: 8px; padding-inline-start: 8px; margin-inline-start: 0";
      const swatch = row.createDiv();
      swatch.style.cssText = "display: flex; flex: none; width: 56px; height: 16px; border-radius: 4px; overflow: hidden";
      const colors = theme.dark ?? theme.light;
      for (const name of SWATCHES) swatch.createDiv().style.cssText = `flex: 1; background: ${colors[name]}`;
      row.createDiv({ cls: "tree-item-inner", text: theme.name }).style.flex = "1";
      if (theme.id === light || theme.id === dark) {
        row.toggleClass("is-active", true);
        setIcon(row.createDiv({ attr: { "aria-label": "On" } }), "check");
      }
      const pick = async () => {
        if ((await ask(theme.id)) !== undefined) await this.load_();
      };
      row.addEventListener("click", pick);
      row.addEventListener("keydown", (event) => event.key === "Enter" && pick());
    }
    if (!found.length) this.list.createDiv({ cls: "setting-item-description", text: "No theme by that name" });
  }
}

module.exports = class ThemeSpace extends Plugin {
  onload() {
    this.registerView(VIEW, (leaf) => new Themes(leaf));
    this.addRibbonIcon("palette", "ThemeSpace", () => this.open());
    this.addCommand({ id: "open", name: "Themes", callback: () => this.open() });
  }

  async open() {
    const { workspace } = this.app;
    let [leaf] = workspace.getLeavesOfType(VIEW);
    if (!leaf) {
      leaf = workspace.getRightLeaf(false);
      await leaf.setViewState({ type: VIEW, active: true });
    }
    await workspace.revealLeaf(leaf);
    leaf.view.find?.inputEl.focus();
  }
};
