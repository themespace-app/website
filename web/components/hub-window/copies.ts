"use client";
import { showCode } from "@core/codes";
import { shippedCode } from "@core/shipped-code";
import type { Theme } from "@core/theme";
import { ownLook } from "@/lib/hub-themes";
import { useRoom } from "./parts";

/** Puts text on the clipboard, and says so. */
export function useCopy() {
  const { act } = useRoom();
  return (text: string, said: string) =>
    navigator.clipboard.writeText(text).then(
      () => act({ do: "say", text: said }),
      () => act({ do: "say", text: "Couldn't copy it." }),
    );
}
/** Copying a theme, and a link to it. One without a code has no link. */
export function useCopies(theme: Theme) {
  const copy = useCopy(),
    { name } = theme;
  if (theme.id === ownLook.id)
    return {
      code: {
        name: `Copy ${name} as JSON`,
        onClick: () =>
          void copy(
            JSON.stringify(theme, null, 2),
            `Copied ${name} as JSON. You can import it in any app.`,
          ),
      },
    };
  return {
    code: {
      name: `Copy the code of ${name}`,
      onClick: async () => {
        const shown = showCode(await shippedCode(theme));
        await copy(shown, `Copied ${shown}, the code of ${name}.`);
      },
    },
    link: {
      name: `Copy a link to ${name}`,
      onClick: async () =>
        void copy(
          `https://themespace.app/themes/${await shippedCode(theme)}`,
          `Copied a link to ${name}.`,
        ),
    },
  };
}
