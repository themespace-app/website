// ThemeSpace in OpenCode. /themespace lists the themes, and picking one changes every app
// in the group. The ThemeSpace hub writes this file.
import { execFile } from "node:child_process"

const program = "@PROGRAM@"

const ask = (...args) =>
  new Promise((done, failed) =>
    execFile(program, ["pick", "--app", "opencode", ...args], { maxBuffer: 1 << 26 }, (error, out, said) =>
      error ? failed(new Error(said.trim() || `The hub's program isn't at ${program} any more.`)) : done(out),
    ),
  )

export default {
  id: "themespace",
  setup(context) {
    const { dialog, toast } = context.ui
    const wrong = (error) => toast.show({ title: "ThemeSpace", message: error.message, variant: "error" })
    async function open(mode = "both") {
      const all = JSON.parse(await ask("--json"))
      const has = (theme) => (theme.light && theme.dark ? undefined : theme.light ? "Only light" : "Only dark")
      const options = all.themes
        .filter((theme) => mode === "both" || theme[mode])
        .map((theme) => {
          const on = ["light", "dark"].filter((half) => all[half] === theme.id)
          const note = on.length === 2 ? "On" : on.length ? `On in ${on[0]} mode` : has(theme)
          return { title: theme.name, value: theme.id, footer: note }
        })
      const others = all.others.length ? `, also for ${all.others.join(", ")}` : ""
      const picked = await dialog.select({
        title: `ThemeSpace${mode === "both" ? "" : ` for ${mode} mode`}${others}`,
        placeholder: "Find a theme",
        current: all.dark ?? all.light ?? undefined,
        options,
        actions: ["light", "dark"].map((half) => ({
          bind: half === "light" ? "ctrl+l" : "ctrl+d",
          title: `Only ${half}`,
          onTrigger(id) {
            dialog.clear()
            ask(id, "--mode", half).catch(wrong)
          },
        })),
      })
      if (picked) await ask(picked, "--mode", mode)
    }
    context.keymap.layer(() => ({
      mode: "global",
      commands: [
        {
          id: "themespace.open",
          title: "ThemeSpace: pick a theme",
          group: "ThemeSpace",
          palette: true,
          slash: { name: "themespace" },
          run: () => open().catch(wrong),
        },
      ],
    }))
  },
}
