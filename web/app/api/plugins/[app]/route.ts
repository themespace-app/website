import { readPlugin } from "@/lib/plugin-source";

export const dynamic = "force-dynamic";
type Context = { params: Promise<{ app: string }> };
/** An app's plugin as files, for a download with others. */
export async function GET(_request: Request, { params }: Context) {
  try {
    const files = await readPlugin((await params).app);
    return files
      ? Response.json(
          { files },
          { headers: { "Cache-Control": "public, max-age=3600" } },
        )
      : Response.json(
          { error: "This app has no plugin to download." },
          { status: 404 },
        );
  } catch {
    return Response.json(
      { error: "The plugin could not be read from GitHub." },
      { status: 502 },
    );
  }
}
