// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at bf926c90, by The kinegraph Authors; adapted (ORIGIN.md).
// The repository, with what a test reads of its committed design system; and a small repository of a
// test's own, removed when the test's file ends: the files given, and, where a test runs one, a
// program of `ui/tools/` with its code.
import { spawnSync } from "node:child_process";
import {
  cpSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import { afterAll } from "vitest";

import { ADDITIONS_FILE, joinedKit, KIT_FILE, TABLE_FILE } from "../../src/files.ts";
import type { Table } from "../../src/table.ts";
import { tableOf } from "./small.ts";

/** The repository's root, from which every path here is named. */
export const ROOT = new URL("../../../../", import.meta.url);

/** Returns the text of a file that the repository holds, by its path from the root. */
export function committed(path: string): string {
  return readFileSync(new URL(path, ROOT), "utf8");
}

/** Returns the committed table of design tokens. */
export function committedTable(): Table {
  return tableOf(committed(TABLE_FILE));
}

/** Returns the committed kit as the sheet carries it, its additions after it. */
export function committedKit(): string {
  return joinedKit(committed(KIT_FILE), committed(ADDITIONS_FILE));
}

/** The tools of the repository, whose programs and code a small repository takes. */
const TOOLS = fileURLToPath(new URL("../../", import.meta.url));

const made: string[] = [];

afterAll(() => {
  for (const root of made) {
    rmSync(root, { recursive: true, force: true });
  }
});

/** Returns the root of a small repository that holds the files given, and nothing else. */
export function holding(files: Readonly<Record<string, string>>): string {
  const root = mkdtempSync(join(tmpdir(), "firstorder-system-"));
  made.push(root);
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  return root;
}

/** Returns a small repository's root as the code of `ui/tools/` takes one. */
export function rooted(root: string): URL {
  return pathToFileURL(`${root}/`);
}

/** Gives a small repository a program of `ui/tools/`, its code, and the packages that they read. */
export function taking(root: string, program: string): void {
  mkdirSync(join(root, "ui/tools"), { recursive: true });
  cpSync(join(TOOLS, program), join(root, "ui/tools", program));
  cpSync(join(TOOLS, "src"), join(root, "ui/tools/src"), { recursive: true });
  symlinkSync(join(TOOLS, "node_modules"), join(root, "ui/tools/node_modules"));
}

/** How long the first start of a program may take, in milliseconds, before a test is timed: it reads every package from the disk. */
export const FIRST_START = 30_000;

/**
 * Runs a program of a small repository with the words given, in `ui/tools/`, where pnpm runs the
 * tools' programs: how it exits, its lines, and what it says on its error stream.
 */
export function run(
  root: string,
  program: string,
  ...words: string[]
): [number | null, string[], string] {
  const ran = spawnSync(process.execPath, [join(root, "ui/tools", program), ...words], {
    cwd: join(root, "ui/tools"),
    encoding: "utf8",
  });
  return [ran.status, ran.stdout.split("\n").filter((line) => line !== ""), ran.stderr];
}
