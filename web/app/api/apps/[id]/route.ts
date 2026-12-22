import { signOutApp } from "@/lib/auth";
import { apiFailure, requireOwner } from "@/lib/store";
export const dynamic = "force-dynamic";
/** Signs one app out. */
export async function DELETE(
  request: Request,
  { params }: { params: Promise<{ id: string }> },
) {
  try {
    const user = await requireOwner(request);
    await signOutApp(user.userId, (await params).id);
    return Response.json({ ok: true });
  } catch (error) {
    return apiFailure(error);
  }
}
