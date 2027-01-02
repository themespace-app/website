import { shipped } from "@core/shipped-codes";
import { getAccountUser } from "@/lib/auth";
import { readCode } from "@core/codes";
import { ApiError, database } from "@/lib/store";
import {
  publishedColumns,
  stillPublic,
  themeByCode,
  toPublished,
  type PublishedRow,
} from "@/lib/theme-codes";

/** The theme an address names, on the server. */
export async function findEntry(id: string) {
  const preset = shipped.find((t) => `preset-${t.id}` === id);
  if (preset)
    return {
      id,
      theme: preset,
      version: 1,
      preset: true,
    };
  const db = await database();
  const row = await db
    .prepare(
      `SELECT ${publishedColumns} FROM published_themes p WHERE p.id = ? AND ${stillPublic}`,
    )
    .bind(id)
    .first<PublishedRow>();
  if (row) return (await toPublished([row]))[0];
  if (!readCode(id)) return null;
  try {
    const coded = await themeByCode(id, (await getAccountUser())?.id);
    return coded && { ...coded, id: coded.code, version: 1 };
  } catch (error) {
    // Too many wrong codes.
    if (error instanceof ApiError) return null;
    throw error;
  }
}
/** The theme the Apps page is for, if its address has one that's there. */
export async function findGiven(theme?: string | string[]) {
  if (typeof theme !== "string") return;
  return theme === "studio" ? theme : ((await findEntry(theme)) ?? undefined);
}
