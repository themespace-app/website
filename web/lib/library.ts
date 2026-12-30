import { parseLibraryItem, type LibraryKind } from "@core/library";
import { database } from "./store";
import { sharingOf } from "./theme-codes";

/** Everything saved to an account, newest first. */
export async function libraryOf(ownerId: string) {
  const db = await database();
  const rows = await db
    .prepare(
      "SELECT kind, item_id, body, revision FROM library_items WHERE owner_id = ? ORDER BY updated_at DESC",
    )
    .bind(ownerId)
    .all<{
      kind: LibraryKind;
      item_id: string;
      body: string;
      revision: number;
    }>();
  const sharing = await sharingOf(
    ownerId,
    rows.results
      .filter((row) => row.kind === "theme")
      .map((row) => ({ id: row.item_id, body: row.body })),
  );
  return rows.results.flatMap((row) => {
    try {
      return [
        {
          kind: row.kind,
          id: row.item_id,
          item: parseLibraryItem(row.kind, JSON.parse(row.body)),
          revision: row.revision,
          ...(row.kind === "theme" && { sharing: sharing.get(row.item_id) }),
        },
      ];
    } catch {
      return [];
    }
  });
}
