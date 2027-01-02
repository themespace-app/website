import type { App } from "./apps";
import type { ZipFile } from "./archive";
import type { PluginFile } from "./plugin-source";

/** The plugins that are copied into place, each in its app's folder. */
export async function pluginFiles(apps: App[]): Promise<ZipFile[]> {
  const packs = await Promise.all(
    apps.map(async ({ id, plugin }) => {
      const copy = plugin!.steps.find((step) => step.copy)?.copy;
      if (!copy) return [];
      const answer = await fetch(`/api/plugins/${id}`);
      if (!answer.ok) throw new Error("The plugin could not be read.");
      const { files } = (await answer.json()) as { files: PluginFile[] };
      return files.map(({ path, base64, run }) => ({
        path: `${id}/${copy.file ? path : `${copy.name}/${path}`}`,
        content: Uint8Array.from(atob(base64), (c) => c.charCodeAt(0)),
        run,
      }));
    }),
  );
  return packs.flat();
}
