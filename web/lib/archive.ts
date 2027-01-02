import { strToU8, zipSync, type Zippable } from "fflate";
import { slugify } from "@core/theme";
export type ZipFile = {
  path: string;
  content: string | Uint8Array;
  /** A program, which has to stay one. */
  run?: boolean;
};
export function zipFiles(name: string, files: ZipFile[]) {
  const input: Zippable = {};
  const prefix = slugify(name);
  for (const file of files) {
    if (
      file.path.startsWith("/") ||
      file.path.split("/").includes("..") ||
      file.path.includes("\\")
    )
      throw new Error("Unsafe export path.");
    input[`${prefix}/${file.path}`] = [
      typeof file.content === "string" ? strToU8(file.content) : file.content,
      {
        mtime: new Date(1980, 0, 1),
        // As Unix has it, where a ZIP's files can't be run otherwise.
        ...(file.run && { os: 3, attrs: 0o100755 << 16 }),
      },
    ];
  }
  return zipSync(input, { level: 6 });
}
