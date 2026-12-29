// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Asks the pinned browser for a picture, and
// once more where it refuses. The browser may refuse a picture of what it has just drawn, and give it
// when asked again, so a refusal is no finding about what is drawn, and a second one stops the program.
import type { Page } from "../browser.ts";

/**
 * What the driver writes before the browser's own answer, where the browser refuses to take a
 * picture. A page that has closed or crashed and a picture that takes too long are told in other
 * words. The driver exports no class for a refusal, so its words are what tell it, and a test holds
 * this copy to the installed driver's own files.
 */
const REFUSED = "Protocol error (Page.captureScreenshot): ";

/** The browser refused a picture twice. */
export class Refused extends Error {}

/** What takes a picture: a page, or what stands for one. */
export type Camera = Pick<Page, "screenshot">;

/** What a picture is asked with: how much of the page it shows, and where it is written, if anywhere. */
type Asked = Parameters<Page["screenshot"]>[0];

/** What a picture is of, as a second refusal names it, and the program that is then run again. */
export interface Subject {
  readonly kind: "board" | "page";
  readonly name: string;
  readonly program: "render" | "check";
}

/** Asks for a picture once. Returns it, or the browser's refusal; any other failure is thrown as it is. */
async function answered(page: Camera, asked: Asked): Promise<Buffer | Error> {
  try {
    return await page.screenshot(asked);
  } catch (error) {
    if (error instanceof Error && error.message.includes(REFUSED)) {
      return error;
    }
    throw error;
  }
}

/** Returns a picture of the subject, asked for once more where the browser refuses it. Throws `Refused` where it refuses again. */
export async function take(
  page: Camera,
  { kind, name, program }: Subject,
  asked: Asked,
): Promise<Buffer> {
  const first = await answered(page, asked);
  if (!(first instanceof Error)) {
    return first;
  }
  const again = await answered(page, asked);
  if (!(again instanceof Error)) {
    return again;
  }
  throw new Refused(
    `the browser refused a picture of the ${kind} \`${name}\` twice, which is no finding about the ${kind}: run the ${program} again (${again.message})`,
  );
}
