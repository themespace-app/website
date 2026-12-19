import { getAuth } from "@/lib/auth";
import { allowHeaders, forAnySite } from "@/lib/store";
export const dynamic = "force-dynamic";

/** Where a desktop app signs in. It may run on a page of its own. */
const forApps = (request: Request) =>
  /^\/api\/auth\/device\/(code|token)$/.test(new URL(request.url).pathname);

async function handler(request: Request) {
  const response = await answer(request);
  return forApps(request)
    ? forAnySite(new Response(response.body, response))
    : response;
}
async function answer(request: Request) {
  try {
    return await (await getAuth()).handler(request);
  } catch (error) {
    console.error(
      "ThemeSpace auth unavailable:",
      error instanceof Error ? error.message : "Unknown error",
    );
    return Response.json(
      {
        message:
          "Account sign-in is temporarily unavailable. Please try again shortly.",
      },
      { status: 503, headers: { "Cache-Control": "no-store" } },
    );
  }
}
export { handler as GET, handler as POST };
export const OPTIONS = (request: Request) =>
  forApps(request)
    ? allowHeaders("Content-Type", "POST")
    : new Response(null, { status: 204 });
