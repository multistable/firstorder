// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The height of each board of the canvas
// `additions`, as a browser measured it, in `heights.json` beside this file: `render.ts` writes it,
// and `draw.ts` draws each board as high as it says.
import { textOf } from "../files.ts";
import { record } from "../json.ts";

/** The file of the heights, by its path from the repository's root. */
export const HEIGHTS_FILE = "ui/tools/src/draw/heights.json";

/** Returns the height that a browser measured for each board, by its file; none where it measured none. */
export function measured(root: URL): Readonly<Record<string, unknown>> {
  return record(JSON.parse(textOf(root, HEIGHTS_FILE) ?? "{}")) ?? {};
}

/** Returns the height that a board is drawn at, for the height that its content needs: the next ten px above it. */
export function heightFor(needed: number): number {
  return Math.ceil((needed + 1) / 10) * 10;
}

/** Returns a height as it is said, and that there is none where there is none. */
function px(height: unknown): string {
  return height === undefined ? "no height" : `${JSON.stringify(height)} px`;
}

/** Returns what is said of each board whose height in the file is not the one measured, with both. */
export function moved(
  held: Readonly<Record<string, unknown>>,
  seen: Readonly<Record<string, number>>,
): string[] {
  return [...new Set([...Object.keys(seen), ...Object.keys(held)])]
    .filter((file) => held[file] !== seen[file])
    .map((file) => `${file}: the file says ${px(held[file])}, and the browser ${px(seen[file])}`);
}
