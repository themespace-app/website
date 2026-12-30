import {
  allowHeaders,
  apiFailure,
  forAnySite,
  requireLibraryReader,
} from "@/lib/store";
import { libraryOf } from "@/lib/library";
export const dynamic = "force-dynamic";
export async function GET(request: Request) {
  // With a token it's an app asking, whose page may be anywhere. A cookie is this site's.
  const answer = await list(request);
  return request.headers.has("authorization") ? forAnySite(answer) : answer;
}
export const OPTIONS = () => allowHeaders("Authorization");
async function list(request: Request) {
  try {
    const user = await requireLibraryReader(request);
    const items = await libraryOf(user.userId);
    return Response.json(
      { owner: user.userId, items },
      { headers: { "Cache-Control": "no-store" } },
    );
  } catch (error) {
    return apiFailure(error);
  }
}
