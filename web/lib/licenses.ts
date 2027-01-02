import type { Theme } from "@core/theme";

type License = Theme["license"];
const credit = "Anyone can use and change it, with credit to you.",
  free = "Anyone can use and change it, no credit needed.",
  same = "Anyone can use and change it. Copies keep this license.";
/** What each license lets others do with a theme, in a line. Not legal advice. */
export const licenseSays: Record<License, string> = {
  "CC0-1.0": free,
  "CC-BY-4.0": credit,
  "CC-BY-SA-4.0":
    "Anyone can use and change it, with credit to you. Copies keep this license.",
  "CC-BY-NC-4.0":
    "Anyone can use and change it, with credit to you, but not to make money.",
  "CC-BY-NC-SA-4.0":
    "With credit to you, and not to make money. Copies keep this license.",
  MIT: credit,
  ISC: credit,
  "BSD-2-Clause": credit,
  "BSD-3-Clause": credit,
  "Apache-2.0":
    "Anyone can use and change it, with credit and a note of changes.",
  "MPL-2.0": same,
  "LGPL-3.0-or-later": same,
  "GPL-2.0-only": same,
  "GPL-2.0-or-later": same,
  "GPL-3.0-only": same,
  "GPL-3.0-or-later": same,
  "AGPL-3.0-only": same,
  "AGPL-3.0-or-later": same,
  Unlicense: free,
  "0BSD": free,
  WTFPL: free,
  "All rights reserved": "Others have to ask you first.",
  Unspecified: "It doesn\u2019t say what others may do.",
};
/** Where its words are. */
export const licenseUrl = (license: License) =>
  license === "All rights reserved" || license === "Unspecified"
    ? undefined
    : `https://spdx.org/licenses/${license}.html`;
