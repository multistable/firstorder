// SPDX-License-Identifier: Apache-2.0
// Two pictures set side by side, in the browser that took them: how many of their pixels differ, by
// how much at most, and where. No picture is written to the disk.
import { type Camera, take } from "../browser/camera.ts";
import type { Page } from "../browser.ts";

/**
 * How many pixels of two pictures may differ. Both are taken in one run of one browser, and a board
 * drawn twice differs in none, so a page may differ from its board in none.
 */
export const DIFFERING = 0;

/** The browser gives no canvas to read a picture from. */
export class Unread extends Error {}

/** How two pictures differ. */
export interface Difference {
  /** How many pixels differ, a pixel that one picture alone has among them. */
  readonly pixels: number;
  /** The most that one channel of a pixel differs by, of 255. */
  readonly most: number;
  /** The box that holds every pixel that differs, in px. */
  readonly box: readonly [left: number, top: number, right: number, bottom: number];
}

/** Runs in the page: compares two pictures, each a PNG written as base64. */
async function compared([one, other]: readonly [string, string]): Promise<Difference | undefined> {
  // oxlint-disable-next-line unicorn/consistent-function-scoping -- the browser is handed this one function by its text, so it calls nothing that stands outside it
  const read = async (text: string): Promise<ImageData | undefined> => {
    const bytes = Uint8Array.from(atob(text), (letter) => letter.codePointAt(0) ?? 0);
    const picture = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
    const context = new OffscreenCanvas(picture.width, picture.height).getContext("2d");
    context?.drawImage(picture, 0, 0);
    return context?.getImageData(0, 0, picture.width, picture.height);
  };
  const [a, b] = await Promise.all([read(one), read(other)]);
  if (a === undefined || b === undefined) {
    return undefined;
  }
  const width = Math.max(a.width, b.width);
  const height = Math.max(a.height, b.height);
  const box: [number, number, number, number] = [width, height, 0, 0];
  let pixels = 0;
  let most = 0;
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      let by = 255;
      if (x < Math.min(a.width, b.width) && y < Math.min(a.height, b.height)) {
        const [i, j] = [(y * a.width + x) * 4, (y * b.width + x) * 4];
        by = Math.max(
          ...[0, 1, 2, 3].map((channel) =>
            Math.abs((a.data[i + channel] ?? 0) - (b.data[j + channel] ?? 0)),
          ),
        );
      }
      if (by > 0) {
        pixels += 1;
        most = Math.max(most, by);
        box[0] = Math.min(box[0], x);
        box[1] = Math.min(box[1], y);
        box[2] = Math.max(box[2], x + 1);
        box[3] = Math.max(box[3], y + 1);
      }
    }
  }
  return { pixels, most, box };
}

/**
 * Takes the picture of a drawn page, whole. The browser is asked for it up to five times, and the
 * address that the page was opened at names it where it was refused.
 */
export async function pictured(page: Camera, address: string): Promise<Buffer> {
  const taken = await take(
    page,
    { kind: "page", name: address, program: "check" },
    { fullPage: true, animations: "disabled", caret: "hide" },
  );
  return taken;
}

/** Returns how two pictures differ, compared in the page given, or nothing where they are one file. */
export async function between(
  page: Page,
  one: Buffer,
  other: Buffer,
): Promise<Difference | undefined> {
  if (one.equals(other)) {
    return undefined;
  }
  const found = await page.evaluate(compared, [
    one.toString("base64"),
    other.toString("base64"),
  ] as const);
  if (found === undefined) {
    throw new Unread("the browser gives no canvas to read a picture from");
  }
  return found.pixels > 0 ? found : undefined;
}

/** Says how two pictures differ, as a measure. */
export function measure({ pixels, most, box: [left, top, right, bottom] }: Difference): string {
  return `${pixels} pixels differ, by ${most} of 255 at most, within ${right - left}×${bottom - top} px at ${left}, ${top}`;
}
