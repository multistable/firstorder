// SPDX-License-Identifier: Apache-2.0
// Draws a page of the app or a signed board in the browser, and sets the two side by side.
import { accessFaults } from "./access.ts";
import { type Browser, confined, type Confinement, open, type Page } from "../browser.ts";
import { differences, type Found } from "./compare.ts";
import { look, type Seen } from "./look.ts";
import { between, DIFFERING, measure, pictured } from "./picture.ts";
import { rawStyles } from "./raw.ts";

/** What is drawn: what the browser says of it, its picture, and the faults that it has alone. */
export interface Drawn {
  readonly seen: Seen;
  readonly picture: Buffer;
  readonly faults: readonly Found[];
}

/** How a page is opened: its address, its window, and what is done to it before it is looked at. */
export interface Opened extends Omit<Confinement, "tell"> {
  readonly address: string;
  readonly before?: (page: Page) => Promise<void>;
  /** Whether it is a page of the app, whose own faults are then looked for. */
  readonly judged: boolean;
}

/** An address that draws no page: nothing in it is a `.k-board`. */
export class Undrawn extends Error {}

/** Returns a finding of a state that is not drawn as it is meant. */
export function amiss(says: string): Found {
  return { title: "screen-state", says };
}

/** Draws a page or a board in a context of its own, and says what is drawn. */
export async function draw(browser: Browser, opened: Opened): Promise<Drawn> {
  const own: Found[] = [];
  const context = await confined(browser, {
    ...opened,
    tell: (address) => {
      own.push(amiss(`it asks for ${address}, which no file answers`));
    },
  });
  context.on("weberror", (thrown) => {
    own.push(amiss(`it fails: ${thrown.error().message}`));
  });
  const page = await open(context, opened.address);
  await opened.before?.(page);
  const seen = await page.evaluate(look);
  if (seen === undefined) {
    const why = own.map(({ says }) => says).join("; ");
    throw new Undrawn(`${opened.address} draws no \`.k-board\` (${why})`);
  }
  const picture = await pictured(page, opened.address);
  if (opened.judged) {
    own.push(...rawStyles(seen.styles), ...(await accessFaults(page)));
  }
  await context.close();
  return { seen, picture, faults: opened.judged ? own : [] };
}

/**
 * Returns every finding of a page beside its signed board: the differences, the page's own faults,
 * then the pictures', which are compared in the blank page given and only where both have one theme.
 */
export async function beside(blank: Page, signed: Drawn, page: Drawn): Promise<Found[]> {
  const found = [...differences(signed.seen, page.seen), ...page.faults];
  if (signed.seen.theme !== page.seen.theme) {
    return found;
  }
  const differs = await between(blank, signed.picture, page.picture);
  return differs === undefined || differs.pixels <= DIFFERING
    ? found
    : [...found, { title: "screen-picture", says: measure(differs) }];
}
