import { bundleFiles as generatePackage } from "@core/package";
import { type Theme } from "@core/theme";
export { zipFiles } from "./archive";
import themeSource from "@core/theme.ts?raw";
import catalogSource from "@core/font-catalog.ts?raw";
import targetSource from "@core/targets.ts?raw";
import installSource from "@core/install.ts?raw";
import appFileSource from "@core/app-files.ts?raw";
import appKitSource from "@core/app-kit.ts?raw";
import desktopAppSource from "@core/desktop-apps.ts?raw";
import linuxAppSource from "@core/linux-apps.ts?raw";
import moreAppSource from "@core/more-apps.ts?raw";
import studioAppSource from "@core/studio-apps.ts?raw";
import exporterSource from "@core/exporters.ts?raw";
import fixtureSource from "@core/component-fixtures.ts?raw";
import packageSource from "@core/package.ts?raw";

/** The files of `appFiles` with the theme's source, a generator and the design system. */
export function repositoryFiles(source: Theme, selected: string[]) {
  return generatePackage(source, selected, true, {
    "theme.ts": themeSource,
    "font-catalog.ts": catalogSource,
    "targets.ts": targetSource,
    "install.ts": installSource,
    "app-files.ts": appFileSource,
    "app-kit.ts": appKitSource,
    "desktop-apps.ts": desktopAppSource,
    "linux-apps.ts": linuxAppSource,
    "more-apps.ts": moreAppSource,
    "studio-apps.ts": studioAppSource,
    "exporters.ts": exporterSource,
    "package.ts": packageSource,
    "component-fixtures.ts": fixtureSource,
  });
}
export function downloadBlob(
  name: string,
  content: string | Uint8Array,
  type = "text/plain",
) {
  const blob = new Blob(
    [typeof content === "string" ? content : new Uint8Array(content).buffer],
    { type },
  );
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1500);
}
