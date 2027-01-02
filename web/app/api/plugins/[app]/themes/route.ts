import { pluginApps, pluginThemes } from "@core/plugin-files";
import { apiFailure } from "@/lib/store";
import { themesForPlugins } from "@/lib/theme-codes";

export const dynamic = "force-dynamic";
type Context = { params: Promise<{ app: string }> };
/** Themes as the plugin in an app carries them. `?q=` is words or a theme's code. */
export async function GET(request: Request, { params }: Context) {
  try {
    const { app } = await params;
    if (!pluginApps.includes(app))
      return Response.json(
        { error: "This app has no plugin." },
        { status: 404 },
      );
    const query = new URL(request.url).searchParams.get("q")?.trim() ?? "";
    const file = pluginThemes(app, await themesForPlugins(query.slice(0, 80)));
    return new Response(file, {
      headers: {
        "Cache-Control": "no-store",
        "Content-Type": file.startsWith("{")
          ? "application/json"
          : "text/tab-separated-values; charset=utf-8",
      },
    });
  } catch (error) {
    return apiFailure(error);
  }
}
