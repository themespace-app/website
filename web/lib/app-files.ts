import { generateTarget } from "@core/exporters";
import { type Theme } from "@core/theme";

/** The theme's files for some apps, a folder for each. */
export const appFiles = (theme: Theme, targets: string[]) =>
  targets.flatMap((id) =>
    generateTarget(theme, id).map((file) => ({
      ...file,
      path: `${id}/${file.path}`,
    })),
  );
