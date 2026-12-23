import { headers } from "next/headers";
import { betterAuth } from "better-auth/minimal";
import { createAuthMiddleware } from "better-auth/api";
import { drizzleAdapter } from "better-auth/adapters/drizzle";
import { deviceAuthorization } from "better-auth/plugins/device-authorization";
import { getDb, getRuntimeConfig, getStorage } from "@/db";
import * as schema from "@/db/schema";
import authMigration from "@/drizzle/0001_accounts.sql?raw";
import deviceMigration from "@/drizzle/0003_device_codes.sql?raw";
import appMigration from "@/drizzle/0005_signed_in_apps.sql?raw";
import saveMigration from "@/drizzle/0006_hub_saves.sql?raw";
import type { AccountUser } from "./account";
import { appName, HUB } from "./app-name";

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;
const SESSION = 7 * DAY;
/** An app can do little, and may be opened now and then. */
const APP_SESSION = 90 * DAY;

let initialized = false;
async function initializeAuth() {
  if (initialized) return;
  // These additive migrations also bootstrap a fresh local D1 preview. Hosted
  // deployments apply the checked-in migrations before serving requests.
  const statements = [authMigration, deviceMigration]
    .join("--> statement-breakpoint")
    .split("--> statement-breakpoint")
    .map((sql) =>
      sql
        .trim()
        .replace(/^CREATE TABLE /, "CREATE TABLE IF NOT EXISTS ")
        .replace(/^CREATE (UNIQUE )?INDEX /, "CREATE $1INDEX IF NOT EXISTS "),
    )
    .filter(Boolean);
  const db = getStorage();
  await db.batch(statements);
  // SQLite can't add a column only if it's missing.
  for (const [column, migration] of [
    ["app", appMigration],
    ["can_save", saveMigration],
  ]) {
    const added = await db
      .prepare("SELECT 1 FROM pragma_table_info('auth_session') WHERE name = ?")
      .bind(column)
      .first();
    if (!added) await db.batch([migration]);
  }
  initialized = true;
}

export async function getAuth() {
  const { secret, baseURL, ipAddressHeaders } = getRuntimeConfig();
  if (!secret || secret.length < 32 || !baseURL) {
    throw new Error(
      "Set BETTER_AUTH_SECRET (at least 32 characters) and BETTER_AUTH_URL before enabling accounts.",
    );
  }
  await initializeAuth();
  return betterAuth({
    appName: "ThemeSpace",
    baseURL,
    secret,
    database: drizzleAdapter(getDb(), {
      provider: "sqlite",
      schema,
      transaction: false,
    }),
    emailAndPassword: {
      enabled: true,
      minPasswordLength: 8,
      maxPasswordLength: 128,
    },
    session: {
      expiresIn: SESSION / 1000,
      updateAge: DAY / 1000,
      additionalFields: {
        app: { type: "string", required: false, input: false },
        canSave: { type: "boolean", required: false, input: false },
      },
    },
    databaseHooks: {
      session: {
        create: {
          before: async (session, context) => {
            if (context?.path !== "/device/token") return;
            return {
              data: {
                ...session,
                app: appName(context.body?.client_id),
                canSave: context.body?.client_id === HUB,
                expiresAt: new Date(Date.now() + APP_SESSION),
              },
            };
          },
        },
      },
    },
    hooks: {
      // The name an app gave is on its code, which is gone once it's used, and
      // comes back only in this answer.
      after: createAuthMiddleware(async (context) => {
        const made = context.context.newSession;
        if (context.path !== "/device/token" || !made) return;
        const { scope } = context.context.returned as { scope?: string };
        await context.context.internalAdapter.updateSession(
          made.session.token,
          { app: appName(context.body?.client_id, scope) },
        );
      }),
    },
    rateLimit: { enabled: true, storage: "database" },
    advanced: {
      cookiePrefix: "themespace",
      ipAddress: { ipAddressHeaders },
    },
    // Email is a login identifier, not a verified claim. Linking and email
    // changes stay disabled until an email verification provider is configured.
    account: { accountLinking: { enabled: false } },
    plugins: [
      deviceAuthorization({
        expiresIn: "10m",
        verificationUri: "/device",
        validateClient: (id) =>
          ["themespace-cli", "themespace-panel", HUB].includes(id),
      }),
    ],
  });
}

const account = (user: {
  id: string;
  name: string;
  email: string;
  emailVerified: boolean;
  createdAt: Date;
}): AccountUser => ({
  id: user.id,
  displayName: user.name,
  email: user.email,
  emailVerified: user.emailVerified,
  createdAt: user.createdAt.toISOString(),
});

/** The token a signed-in device sends, if this request carries one. */
export const bearerToken = (request: Request) =>
  /^Bearer ([\w-]{1,200})$/i.exec(
    request.headers.get("authorization") ?? "",
  )?.[1] ?? null;

/**
 * The account a signed-in device's token belongs to. Only the routes that call
 * this accept a token: what a device may do is decided there, not by Better
 * Auth's bearer plugin, which would accept one everywhere.
 */
export async function getTokenUser(
  token: string,
): Promise<(AccountUser & { canSave: boolean }) | null> {
  const { internalAdapter } = await (await getAuth()).$context;
  const found = await internalAdapter.findSession(token);
  const now = Date.now();
  // A browser's session isn't a device's token.
  if (!found?.session.app || found.session.expiresAt.getTime() <= now)
    return null;
  // Using it keeps it, as it does in a browser.
  if (found.session.expiresAt.getTime() - now < APP_SESSION - HOUR)
    await internalAdapter.updateSession(token, {
      expiresAt: new Date(now + APP_SESSION),
      updatedAt: new Date(now),
    });
  return { ...account(found.user), canSave: found.session.canSave === true };
}
export async function endTokenSession(token: string) {
  const { internalAdapter } = await (await getAuth()).$context;
  await internalAdapter.deleteSession(token);
}

export type SignedInApp = {
  id: string;
  name: string;
  signedInAt: number;
  usedAt: number;
};
/** The apps and terminals signed in to an account, without their tokens. */
export async function signedInApps(userId: string) {
  const { results } = await getStorage()
    .prepare(
      "SELECT id, app AS name, created_at AS signedInAt, updated_at AS usedAt FROM auth_session WHERE user_id = ? AND app IS NOT NULL AND expires_at > ? ORDER BY updated_at DESC",
    )
    .bind(userId, Date.now())
    .all<SignedInApp>();
  return results;
}
export async function signOutApp(userId: string, id: string) {
  await getStorage()
    .prepare(
      "DELETE FROM auth_session WHERE id = ? AND user_id = ? AND app IS NOT NULL",
    )
    .bind(id, userId)
    .run();
}

export async function getAccountUser(): Promise<AccountUser | null> {
  const requestHeaders = await headers();
  if (!requestHeaders.get("cookie")?.includes("themespace.session_token="))
    return null;
  const auth = await getAuth();
  const current = await auth.api.getSession({ headers: requestHeaders });
  if (!current) return null;
  return account(current.user);
}
