import { bundleFiles as generatePackage } from "@core/package";
import { type Theme } from "@core/theme";
export { zipFiles } from "./archive";
import themeSource from "@core/theme.ts?raw";
import catalogSource from "@core/font-catalog.ts?raw";
import targetSource from "@core/targets.ts?raw";
import exporterSource from "@core/exporters.ts?raw";
import fixtureSource from "@core/component-fixtures.ts?raw";
import packageSource from "@core/package.ts?raw";

export function bundleFiles(
  source: Theme,
  selected: string[],
  repository = false,
) {
  return generatePackage(source, selected, repository, {
    "theme.ts": themeSource,
    "font-catalog.ts": catalogSource,
    "targets.ts": targetSource,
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
