"use client";

import { Settings, UserRound } from "lucide-react";
import { UserButton } from "./auth/user/user-button";
import { useAccountActions } from "./account-provider";

/** `ready` is when the draft is there to take along to sign in. */
export function AccountButton({ ready }: { ready: boolean }) {
  const { signOut, signingOut } = useAccountActions();
  return (
    <div className="account-ui header-account">
      <UserButton
        align="end"
        variant="ghost"
        className="account-trigger"
        hideSettings
        onSignOut={signOut}
        waiting={!ready}
        signingOut={signingOut}
        links={[
          {
            label: "My account",
            href: "/account",
            icon: <UserRound className="text-muted-foreground" />,
            visibility: "authenticated",
          },
          {
            label: "Settings",
            href: "/settings",
            icon: <Settings className="text-muted-foreground" />,
          },
        ]}
      />
    </div>
  );
}
