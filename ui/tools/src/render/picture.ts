// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Takes the pictures of a board, and asks
// for one once more where the browser refuses it. The browser may refuse a picture of a board that it
// has just drawn and measured, and give it when asked again, so a refusal is no finding about the
// board, and a second one stops the render.
import { fileURLToPath } from "node:url";

import type { Page } from "../browser.ts";
import { WINDOW } from "./inspect.ts";

/** The height of each slice of a board's picture, for a reader who cannot open one so tall. */
const SLICE = 1600;

/**
 * What the driver writes before the browser's own answer, where the browser refuses to take a
 * picture. A page that has closed or crashed and a picture that takes too long are told in other
 * words. The driver exports no class for a refusal, so its words are what tell it.
 */
const REFUSED = "Protocol error (Page.captureScreenshot): ";

/** The browser refused a picture twice. */
export class Refused extends Error {}

/** What takes a picture: a page, or what stands for one. */
type Camera = Pick<Page, "screenshot">;

/** What a picture is asked with: where it is written, and how much of the page it shows. */
type Asked = Parameters<Page["screenshot"]>[0];

/** Asks for a picture once. Returns the browser's refusal, or nothing where the picture is taken; any other failure is thrown as it is. */
async function refusal(page: Camera, asked: Asked): Promise<Error | undefined> {
  try {
    await page.screenshot(asked);
    return undefined;
  } catch (error) {
    if (error instanceof Error && error.message.includes(REFUSED)) {
      return error;
    }
    throw error;
  }
}

/** Takes a picture of the board named, asked for once more where the browser refuses it. Throws `Refused` where it refuses again. */
async function take(page: Camera, name: string, asked: Asked): Promise<void> {
  if ((await refusal(page, asked)) === undefined) {
    return;
  }
  const again = await refusal(page, asked);
  if (again !== undefined) {
    throw new Refused(
      `the browser refused a picture of the board \`${name}\` twice, which is no finding about the board: run the render again (${again.message})`,
    );
  }
}

/** Takes the picture of a board, whole and in slices down to the height shown, each named by the board, in the folder given. */
export async function pictured(
  page: Camera,
  folder: URL,
  name: string,
  shown: number,
): Promise<void> {
  const picture = fileURLToPath(new URL(`${name}.png`, folder));
  await take(page, name, { path: picture, fullPage: true });
  for (let part = 1; (part - 1) * SLICE < shown; part += 1) {
    const y = (part - 1) * SLICE;
    const path = fileURLToPath(new URL(`slices/${name}-${part}.png`, folder));
    const clip = { x: 0, y, width: WINDOW.width, height: Math.min(SLICE, shown - y) };
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page takes one picture at a time
    await take(page, name, { path, fullPage: true, clip });
  }
}
