# ThemeSpace for VS Code

Pick, make and change your theme in VS Code's side bar, for light and for dark. It also works in
VSCodium, and should in Cursor, where it hasn't been tried.

- **Click the palette** in the side bar, then a theme. Every open window changes at once.
- **System, Light and Dark** choose which half you see. System follows the computer.
- **Make your own**, or add one from a code, JSON or a file.

It works offline and contacts nobody. Nothing changes until you pick a theme. To go back, pick any
other theme with **Preferences: Color Theme**, or remove the extension.

The ThemeSpace hub installs it too. Then a theme picked here is for every app in VS Code's group, and
the panel says which. The hub carries its own copy: after a change here, run `npm run hub`.

It isn't in a store yet. To build it: `npm install && npm run pack`, then
`code --install-extension themespace.vsix`.
