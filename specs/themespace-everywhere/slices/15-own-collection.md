# 15 An app's own Explore, from one file

**Unlocks:** a developer adds themes without releasing their app, and without ThemeSpace.
Agreed on 2026-12-22, for after slice 13.

- The developer puts a file from `themespace catalog` on their own server and gives the
  panel its address. **Explore** then shows those themes, with search done in the app.
- It works with `online` off. The app contacts that address and nothing else, and only
  when someone opens Explore. ThemeSpace isn't told.
- The last copy is kept, so Explore still works without a network.
- A full server of their own, where people publish, is out: it needs accounts and
  moderation. `server` already points a panel somewhere else.

**Verify:** with `online` off, only the developer's address is asked, in all three
libraries; a broken or missing file says so and keeps the last copy.
