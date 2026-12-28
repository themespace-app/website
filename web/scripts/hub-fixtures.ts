import { writeFileSync } from "node:fs";
import { hubFiles } from "@core/rust-fixtures";

for (const [file, text] of Object.entries(hubFiles())) {
  writeFileSync(new URL(`../../rust/themespace-cli/${file}`, import.meta.url), text);
  console.log(`rust/themespace-cli/${file}`);
}
