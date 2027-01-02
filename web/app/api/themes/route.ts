import { apiFailure, forAnySite, readTheme, requireOwner } from "@/lib/store";
import { publicThemes, publish } from "@/lib/theme-codes";
export const dynamic = "force-dynamic";
/** The newest version of each public theme; `?q=` looks through names and authors. */
export async function GET(request: Request) {
  try {
    const query = new URL(request.url).searchParams.get("q")?.trim();
    return forAnySite(
      Response.json(
        { themes: await publicThemes(query?.slice(0, 80)) },
        { headers: { "Cache-Control": "no-store" } },
      ),
    );
  } catch (error) {
    return forAnySite(apiFailure(error));
  }
}
export async function POST(request: Request) {
  try {
    const user = await requireOwner(request),
      theme = await readTheme(request);
    return Response.json(await publish(user.userId, theme), { status: 201 });
  } catch (error) {
    return apiFailure(error);
  }
}
