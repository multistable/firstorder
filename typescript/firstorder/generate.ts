// SPDX-License-Identifier: Apache-2.0
// Writes the package's types from the schemas of `contracts/`, a module for each. It follows
// kinegraph's at d1a5293.
//
// Run from the repository's root:
//
// - `pnpm --dir typescript/firstorder run generate` writes each file that is stale, and prints `wrote <path>`;
// - with `--check` it writes nothing, prints `stale <path>` with the command that mends it, and exits 1.
import { existsSync } from "node:fs";
import { readdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

import { compileFromFile } from "json-schema-to-typescript";

const COMMAND = "pnpm --dir typescript/firstorder run generate";

/** The repository's root, from which every path here is named. */
const ROOT = new URL("../../", import.meta.url);

/** The folder of the schemas, and the folder of the modules written from them. */
const [SCHEMAS, MODULES] = ["contracts/", "typescript/firstorder/src/contracts/"];

/** Returns each generated file, and the schema that it is written from: one for each schema. */
export async function files(): Promise<{ path: string; schema: string }[]> {
  const names = await readdir(new URL(SCHEMAS, ROOT));
  const schemas = names.filter((name) => name.endsWith(".json")).toSorted();
  return schemas.map((name) => ({
    path: `${MODULES}${name.replace(/\.json$/u, ".ts")}`,
    schema: `${SCHEMAS}${name}`,
  }));
}

/** Returns the types that a schema states, as its generated file holds them. */
export function written(schema: string): Promise<string> {
  return compileFromFile(fileURLToPath(new URL(schema, ROOT)), {
    // A field that the schema does not name is the reader's to pass over, and is no part of the type.
    additionalProperties: false,
    bannerComment: `// SPDX-License-Identifier: Apache-2.0
// Written from \`${schema}\`, and never by hand, by:
//     ${COMMAND}`,
  });
}

/** Returns whether the committed text, or none where the file does not exist, is not what its schema says now. */
export function stale(committed: string | undefined, text: string): boolean {
  return committed !== text;
}

/** Writes a file where it is stale, or with `check` only finds that it is. Returns the line that says so, or none. */
async function renew(check: boolean, path: string, schema: string): Promise<string[]> {
  const place = new URL(path, ROOT);
  const committed = existsSync(place) ? await readFile(place, "utf8") : undefined;
  const text = await written(schema);
  if (!stale(committed, text)) {
    return [];
  }
  if (check) {
    process.exitCode = 1;
    return [`stale ${path}: run \`${COMMAND}\`, and commit what it writes`];
  }
  await writeFile(place, text);
  return [`wrote ${path}`];
}

if (import.meta.main) {
  const words = process.argv.slice(2);
  const check = words.length === 1 && words[0] === "--check";
  if (!check && words.length > 0) {
    throw new Error("give nothing, which writes the files, or `--check`");
  }
  const listed = await files();
  const said = await Promise.all(listed.map(({ path, schema }) => renew(check, path, schema)));
  for (const line of said.flat()) {
    // oxlint-disable-next-line eslint/no-console -- this is a program, and the line is what it says
    console.log(line);
  }
}
