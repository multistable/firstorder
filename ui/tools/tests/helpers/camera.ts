// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). A stand-in for the page that a picture is
// asked of, so that no browser starts, and the browser's refusal of one.
import type { Camera } from "../../src/browser/camera.ts";

/** What the browser answers when it refuses a picture, as the driver says it. */
export const REFUSAL =
  "page.screenshot: Protocol error (Page.captureScreenshot): Unable to capture screenshot";

/** The picture that the stand-in gives. */
export const PICTURE = Buffer.from("a picture");

/**
 * Returns a stand-in for a page, and what it was asked for. It answers each ask in turn by the
 * failure given, or by a picture where none is given or none is left.
 */
export function camera(...answers: (Error | undefined)[]): { page: Camera; asks: unknown[] } {
  const asks: unknown[] = [];
  const page = {
    screenshot: async (asked: unknown): Promise<Buffer> => {
      asks.push(asked);
      const failure = await Promise.resolve(answers.shift());
      if (failure !== undefined) {
        throw failure;
      }
      return PICTURE;
    },
  };
  return { page, asks };
}
