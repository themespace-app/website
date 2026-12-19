import {
  bearerToken,
  endTokenSession,
  getAccountUser,
  getTokenUser,
} from "@/lib/auth";
import { allowHeaders, forAnySite } from "@/lib/store";
export const dynamic = "force-dynamic";
const noStore = { headers: { "Cache-Control": "no-store" } };

/** Whose account this is, for a browser or a signed-in device. */
export async function GET(request: Request) {
  if (!request.headers.has("authorization"))
    return Response.json({ user: await getAccountUser() }, noStore);
  const token = bearerToken(request),
    user = token ? await getTokenUser(token) : null;
  // Other people's apps ask this, and an email address is none of their business.
  return forAnySite(
    Response.json(
      { user: user && { id: user.id, displayName: user.displayName } },
      noStore,
    ),
  );
}

/** Signs a device out. Browsers sign out through Better Auth. */
export async function DELETE(request: Request) {
  const token = bearerToken(request);
  if (!token)
    return Response.json(
      { error: "Send the device's token." },
      { status: 401 },
    );
  await endTokenSession(token);
  return forAnySite(Response.json({ ok: true }, noStore));
}
export const OPTIONS = () => allowHeaders("Authorization", "GET, DELETE");
