// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Asks the pinned browser for a picture, and
// up to four times more where it refuses, each after a pause. The browser may refuse a picture where
// its frame is not drawn yet or the machine is busy, and give it a moment later, so a refusal is no
// finding about what is drawn. A picture that is given after a refusal is said on the standard error,
// so that the log of a run shows how often the browser refuses, and a fifth refusal stops the program.
import type { Page } from "../browser.ts";

/**
 * What the driver writes before the browser's own answer, where the browser refuses to take a
 * picture. A page that has closed or crashed and a picture that takes too long are told in other
 * words. The driver exports no class for a refusal, so its words are what tell it, and a test holds
 * this copy to the installed driver's own files.
 */
const REFUSED = "Protocol error (Page.captureScreenshot): ";

/** How long the page is left alone before each further asking, in milliseconds. */
const PAUSES = [250, 500, 1000, 2000];

/** The browser refused a picture at every asking. */
export class Refused extends Error {}

/** What takes a picture, and waits before it is asked again: a page, or what stands for one. */
export type Camera = Pick<Page, "screenshot" | "waitForTimeout">;

/** What a picture is asked with: how much of the page it shows, and where it is written, if anywhere. */
type Asked = Parameters<Page["screenshot"]>[0];

/** What a picture is of, as what is said of a refusal names it, and the program that is run again after the last one. */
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

/**
 * Returns a picture of the subject. Where the browser refuses it, it is asked for up to four times
 * more, each after a pause that doubles from a quarter of a second, and one that is given so is said
 * in a line on the standard error: the subject, and which asking gave it. Throws `Refused` where the
 * browser refuses it all five times. Any other failure is thrown at once, as it is.
 */
export async function take(
  page: Camera,
  { kind, name, program }: Subject,
  asked: Asked,
): Promise<Buffer> {
  const refused = `the browser refused a picture of the ${kind} \`${name}\``;
  let answer = await answered(page, asked);
  let askings = 1;
  for (const pause of PAUSES) {
    if (!(answer instanceof Error)) {
      break;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the browser is left alone before it is asked again
    await page.waitForTimeout(pause);
    // oxlint-disable-next-line eslint/no-await-in-loop -- a picture is asked for again only where it was refused
    answer = await answered(page, asked);
    askings += 1;
  }
  if (answer instanceof Error) {
    throw new Refused(
      `${refused} ${askings} times, which is no finding about the ${kind}: run the ${program} again (${answer.message})`,
    );
  }
  if (askings > 1) {
    // oxlint-disable-next-line eslint/no-console -- the line is for the log of the run, and is no part of what the program finds
    console.error(`${refused}, and gave it at asking ${askings} of ${PAUSES.length + 1}`);
  }
  return answer;
}
