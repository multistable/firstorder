// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Takes the pictures of a board, whole and
// in slices, each asked for as `src/browser/camera.ts` says.
import { fileURLToPath } from "node:url";

import { type Camera, type Subject, take } from "../browser/camera.ts";
import { WINDOW } from "./inspect.ts";

/** The height of each slice of a board's picture, for a reader who cannot open one so tall. */
const SLICE = 1600;

/** Takes the pictures of a board, whole and in slices down to the height shown, each named by the board, in the folder given. */
export async function pictured(
  page: Camera,
  folder: URL,
  name: string,
  shown: number,
): Promise<void> {
  const board: Subject = { kind: "board", name, program: "render" };
  const picture = fileURLToPath(new URL(`${name}.png`, folder));
  await take(page, board, { path: picture, fullPage: true });
  for (let part = 1; (part - 1) * SLICE < shown; part += 1) {
    const y = (part - 1) * SLICE;
    const path = fileURLToPath(new URL(`slices/${name}-${part}.png`, folder));
    const clip = { x: 0, y, width: WINDOW.width, height: Math.min(SLICE, shown - y) };
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page takes one picture at a time
    await take(page, board, { path, fullPage: true, clip });
  }
}
