// ThemeSpace in Claude Code. /themespace opens a pane of the themes, and picking one
// changes every app in the group. The ThemeSpace hub writes this file.
import type { Register } from 'claude-code'

const PROGRAM = '@PROGRAM@'
const PANE = 'themespace'
const SWATCHES = ['background', 'surface', 'muted', 'accent', 'syntaxString', 'syntaxKeyword', 'syntaxNumber']

type Colors = Record<string, string>
type Theme = { id: string; name: string; light: Colors | null; dark: Colors | null }
type All = { others: string[]; light: string | null; dark: string | null; themes: Theme[] }

async function ask($: any, ...args: string[]): Promise<string> {
  const { exitCode, stdout, stderr } = await $.process.run([PROGRAM, 'pick', '--app', 'claude', ...args])
  if (exitCode !== 0) throw new Error(stderr.trim())
  return stdout
}

const wrong = (error: unknown) => `ThemeSpace: ${(error as Error).message}`

export const register: Register = on => {
  let all: All | undefined
  let find = ''

  on('session.start', async ($, e, next) => {
    await $.command.register({
      name: 'themespace',
      description: 'Pick a theme for Claude Code and the apps grouped with it',
    })
    return next(e)
  })

  on('command.run', { command: 'themespace' }, async $ => {
    try {
      all = JSON.parse(await ask($, '--json')) as All
    } catch (error) {
      return { text: wrong(error) }
    }
    find = ''
    await $.ui.open({ id: PANE, title: 'ThemeSpace', focus: true, closeOnEscape: true, rows: 22 })
    $.ui.invalidate('ui.render')
    return {}
  })

  on('ui.render', { component: 'Pane', requestId: PANE }, async ($, e) => {
    const { Box, Text, Button, Input } = $.ui.resolve(e)
    if (!all) return <Text dimColor>Type /themespace to see the themes.</Text>
    const { themes, others, light, dark } = all
    const shown = themes.filter(theme => theme.name.toLowerCase().includes(find.toLowerCase()))
    const room = Math.max(3, (e.viewport?.rows ?? 22) - 5)
    const pick = async (theme: Theme | undefined) => {
      if (!theme) return
      await $.ui.close({ id: PANE })
      try {
        await ask($, theme.id)
      } catch (error) {
        $.ui.toast(wrong(error))
      }
    }
    return (
      <Box flexDirection="column">
        {others.length > 0 && <Text dimColor>Also changes {others.join(', ')}</Text>}
        <Input
          key="find"
          label="Find: "
          placeholder="type a name"
          submitLabel="put on the first"
          value={find}
          autoFocus
          onInput={value => {
            find = value
            $.ui.invalidate('ui.render')
          }}
          onSubmit={() => pick(shown[0])}
        />
        {shown.length === 0 && <Text dimColor>No theme by that name</Text>}
        {shown.slice(0, room).map(theme => {
          const colors = theme.dark ?? theme.light ?? {}
          const isOn = theme.id === light || theme.id === dark
          return (
            <Box key={theme.id} gap={1}>
              <Text>
                {SWATCHES.map(name => (
                  <Text color={colors[name]}>██</Text>
                ))}
              </Text>
              <Button key={theme.id} plain label={theme.name} onPress={() => pick(theme)} />
              {isOn && <Text dimColor>on</Text>}
            </Box>
          )
        })}
        {shown.length > room && <Text dimColor>{shown.length - room} more. Type to find one.</Text>}
      </Box>
    )
  })
}
