import { apiFailure, database, forAnySite } from "@/lib/store";
import {
  publishedColumns,
  stillPublic,
  toPublished,
  type PublishedRow,
} from "@/lib/theme-codes";
export const dynamic = "force-dynamic";
type Context = { params: Promise<{ id: string }> };
export const GET = async (_request: Request, context: Context) =>
  forAnySite(await published(context));
async function published({ params }: Context) {
  try {
    const { id } = await params,
      db = await database();
    const row = await db
      .prepare(
        `SELECT ${publishedColumns} FROM published_themes p WHERE p.id = ? AND ${stillPublic}`,
      )
      .bind(id)
      .first<PublishedRow>();
    if (!row)
      return Response.json(
        { error: "This theme could not be found." },
        { status: 404 },
      );
    return Response.json((await toPublished([row]))[0]);
  } catch (error) {
    return apiFailure(error);
  }
}
