import { signedInApps } from "@/lib/auth";
import { apiFailure, requireOwner } from "@/lib/store";
export const dynamic = "force-dynamic";
/** The apps signed in to your account. */
export async function GET(request: Request) {
  try {
    const user = await requireOwner(request);
    return Response.json(
      { apps: await signedInApps(user.userId) },
      { headers: { "Cache-Control": "no-store" } },
    );
  } catch (error) {
    return apiFailure(error);
  }
}
