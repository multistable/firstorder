// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). A stand-in for the page that a picture is
// asked of, so that no browser starts and no test waits, and the browser's refusal of one.
import { onTestFinished, vi } from "vitest";

import type { Camera } from "../../src/browser/camera.ts";

/** What the browser answers when it refuses a picture, as the driver says it. */
export const REFUSAL =
  "page.screenshot: Protocol error (Page.captureScreenshot): Unable to capture screenshot";

/** Returns the browser's refusal of a picture, as many times over as is asked. */
export function refusals(times: number): Error[] {
  return Array.from({ length: times }, () => new Error(REFUSAL));
}

/** The picture that the stand-in gives. */
export const PICTURE = Buffer.from("a picture");

/** A stand-in for a page, and what a test reads of it. */
interface StandIn {
  readonly page: Camera;
  /** What the page was asked for, each time. */
  readonly asks: readonly unknown[];
  /** What was done, in its order: `"asked"` for each asking, and each pause by its length in milliseconds. */
  readonly order: readonly ("asked" | number)[];
  /** Each line that was said on the standard error until the test ended. None of them is printed. */
  readonly said: readonly unknown[];
}

/**
 * Returns a stand-in for a page. It answers each asking in turn by the failure given, or by a picture
 * where none is given or none is left, and ends each pause at once.
 */
export function camera(...answers: (Error | undefined)[]): StandIn {
  const asks: unknown[] = [];
  const order: ("asked" | number)[] = [];
  const said: unknown[] = [];
  const page = {
    screenshot: async (asked: unknown): Promise<Buffer> => {
      asks.push(asked);
      order.push("asked");
      const failure = await Promise.resolve(answers.shift());
      if (failure !== undefined) {
        throw failure;
      }
      return PICTURE;
    },
    waitForTimeout: async (pause: number): Promise<void> => {
      order.push(pause);
      await Promise.resolve();
    },
  };
  const spy = vi.spyOn(console, "error").mockImplementation((line: unknown) => {
    said.push(line);
  });
  onTestFinished(() => {
    spy.mockRestore();
  });
  return { page, asks, order, said };
}
