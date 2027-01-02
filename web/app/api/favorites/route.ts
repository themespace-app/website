import { apiFailure, database, requireOwner } from "@/lib/store";
export const dynamic = "force-dynamic";
/** The person's favorites, the last starred first. */
export async function GET() {
  try {
    const user = await requireOwner(),
      db = await database();
    const rows = await db
      .prepare(
        "SELECT theme FROM theme_favorites WHERE owner_id = ? ORDER BY added_at DESC, theme",
      )
      .bind(user.userId)
      .all<{ theme: string }>();
    return Response.json(
      { favorites: rows.results.map(({ theme }) => theme) },
      { headers: { "Cache-Control": "no-store" } },
    );
  } catch (error) {
    return apiFailure(error);
  }
}
