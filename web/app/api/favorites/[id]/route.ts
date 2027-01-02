import { ApiError, apiFailure, database, requireOwner } from "@/lib/store";
import { favoriteLimit, isKept } from "@/lib/favorites";
export const dynamic = "force-dynamic";
type Context = { params: Promise<{ id: string }> };
async function address({ params }: Context) {
  const { id } = await params;
  if (!isKept(id)) throw new ApiError("This theme could not be found.", 404);
  return id;
}
/** Adds one. It's fine if it's there already. */
export async function PUT(request: Request, context: Context) {
  try {
    const user = await requireOwner(request),
      id = await address(context),
      db = await database();
    await db
      .prepare(
        "INSERT INTO theme_favorites (owner_id, theme, added_at) SELECT ?, ?, ? WHERE (SELECT COUNT(*) FROM theme_favorites WHERE owner_id = ?) < ? ON CONFLICT(owner_id, theme) DO NOTHING",
      )
      .bind(
        user.userId,
        id,
        new Date().toISOString(),
        user.userId,
        favoriteLimit,
      )
      .run();
    const kept = await db
      .prepare(
        "SELECT 1 AS yes FROM theme_favorites WHERE owner_id = ? AND theme = ?",
      )
      .bind(user.userId, id)
      .first();
    if (!kept)
      throw new ApiError(
        `You can keep ${favoriteLimit} favorites. Take one out to make room.`,
        409,
      );
    return Response.json({ favorite: true });
  } catch (error) {
    return apiFailure(error);
  }
}
export async function DELETE(request: Request, context: Context) {
  try {
    const user = await requireOwner(request),
      id = await address(context),
      db = await database();
    await db
      .prepare("DELETE FROM theme_favorites WHERE owner_id = ? AND theme = ?")
      .bind(user.userId, id)
      .run();
    return Response.json({ favorite: false });
  } catch (error) {
    return apiFailure(error);
  }
}
