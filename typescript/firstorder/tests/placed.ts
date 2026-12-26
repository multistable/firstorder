// SPDX-License-Identifier: Apache-2.0
// Contracts placed in a folder of their own, for the tests of what the generator writes and refuses
// there: the place, a contract that the others refer to, and the header of a module written there.
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import { onTestFinished } from "vitest";

import type { Place } from "../references.ts";

/** Returns a place in a folder of its own, removed once the test ends, whose `contracts/` holds the schemas given by their file's names, and whose `modules/` is empty. */
export async function placed(schemas: Record<string, unknown>): Promise<Place> {
  const folder = await mkdtemp(join(tmpdir(), "generate-"));
  onTestFinished(() => rm(folder, { recursive: true }));
  const root = pathToFileURL(`${folder}/`);
  await Promise.all(["contracts/", "modules/"].map((made) => mkdir(new URL(made, root))));
  const writes = Object.entries(schemas).map(([name, schema]) =>
    writeFile(new URL(`contracts/${name}`, root), JSON.stringify(schema)),
  );
  await Promise.all(writes);
  return { root, schemas: "contracts/", modules: "modules/", calls: "calls/" };
}

/** The header of each module that the generator writes for a contract of a place. */
export function header(file: string): string {
  return `// SPDX-License-Identifier: Apache-2.0
// Written from \`contracts/${file}\`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate
`;
}

/** A contract whose root and note others refine, import, and name again. */
export const SIGHTING: Record<string, unknown> = {
  title: "Seen",
  type: "object",
  properties: { p: { type: "number" } },
  $defs: { Note: { type: "number" } },
};
