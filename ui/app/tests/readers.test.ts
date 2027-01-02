// SPDX-License-Identifier: Apache-2.0
// Whose a page is: one person's in one organisation. What tells an open page that another reader signed in
// beside it, and what becomes of the page then.
import { createElement, useState } from "react";
import { afterEach, beforeEach, expect, test } from "vitest";

import { Again, EVERY, ForEachReader, PAGES, type Whose } from "../src/shell/server/again.ts";
import { listening, said, says } from "./helpers/channel.ts";
import { does, drawing, meanwhile } from "./helpers/hook.ts";
import { ADA, gone, open, type Page, passes, stands } from "./helpers/open.ts";

let page: Page;

beforeEach(() => {
  ({ page } = stands());
});

afterEach(() => {
  gone();
});

/** Another member of Ada's organisation. */
const BEN: Whose = { ...ADA, actor: "a-ben" };

/** Another reader than Ada, by what is another of them. */
const OTHERS = [
  ["another person", BEN],
  ["another organisation", { ...ADA, organisation: "marrow" }],
] as const;

/**
 * A page that finds another reader than its own is over, and what waited on it waits no more.
 *
 * Scenario: Ada's act wrote the line 900, and her window is hidden before the page was read again. Meanwhile
 * somebody else signs in in that browser; and so where Ada signs in to another organisation. The log stands at
 * 120. Her window is shown again, and an hour passes.
 *
 * Expected behavior:
 * - a new page is asked for, once, and this one shows what it did, with nothing of the other reader's;
 * - nothing of the day is asked for the other reader by this page, and nothing at all as time passes, though no
 *   reading ever held the line that the act waits for.
 */
test.for(OTHERS)("a page that is read for %s is over", async ([, whose]) => {
  const { asked, server, again, another } = open();
  await passes(0);
  asked();
  page.turns("hidden");
  void again.holds(900);
  Object.assign(server, { whose, place: 120 });
  page.turns("visible");
  await passes(360 * EVERY);

  expect({ calls: asked(), opened: another.mock.calls.length }).toEqual({ calls: [], opened: 1 });
  expect(again.shown()).toMatchObject({ facts: "day 1" });
});

/**
 * A page hears of a reader who signed in in another window, where the log says nothing of it.
 *
 * Scenario: Ada has a page open, and nothing is written. Ben signs in in another window of her browser, which
 * opens a page of his.
 *
 * Expected behavior:
 * - Ada's page is read at once, with no wait for its next asking, and is over;
 * - Ben's page stands, and was read once;
 * - each page said whose it is by the two ids alone.
 */
test("a page hears of another reader, and is over at once", async () => {
  const ada = open();
  await passes(1000);
  ada.server.whose = BEN;
  const ben = open(BEN);
  await passes(1);

  expect([ada.another.mock.calls.length, ben.another.mock.calls.length]).toEqual([1, 0]);
  expect([ada.asked(), ben.asked()]).toEqual([["whole"], ["whole"]]);
  expect(said()).toEqual([ADA, BEN]);
});

/**
 * A page that hears of its own reader, or of nobody, asks nothing for it.
 *
 * Scenario: Ada has a page open, and opens another. A page of a later version says something else.
 *
 * Expected behavior:
 * - the first page asks nothing of either, and is not over;
 * - each page listens for as long as it is open, and no longer.
 */
test("a page that hears of its own reader asks nothing", async () => {
  const first = open();
  await passes(0);
  first.asked();
  const second = open();
  await passes(0);
  for (const other of [undefined, "a-ben", { actor: "a-ben" }, { ...ADA, actor: 7 }]) {
    says(PAGES, other);
  }
  await passes(EVERY - 1);
  const ends = [listening()];
  first.leave();
  second.leave();
  ends.push(listening());

  expect(first.asked()).toEqual([]);
  expect(first.another).not.toHaveBeenCalled();
  expect(ends).toEqual([2, 0]);
});

/**
 * What was read while another reader signed in may be of the two, and is not shown.
 *
 * Scenario: Ada's page is being read a second time, and was told that it is hers. Ben signs in before the rest is
 * read, and a page of his says so. Then that reading ends.
 *
 * Expected behavior:
 * - the page shows what it did before the reading, and never what that gave;
 * - it is read at once after it, and is over.
 */
test("a reading in which another reader signed in is not shown", async () => {
  const { server, again, another } = open();
  await passes(0);
  const { promise, resolve } = Promise.withResolvers<void>();
  Object.assign(server, { place: 2, until: promise });
  again.now();
  await passes(0);
  server.whose = BEN;
  const ben = open(BEN);
  await passes(0);
  expect(another).not.toHaveBeenCalled();
  resolve();
  await passes(0);

  expect(again.shown()).toMatchObject({ facts: "day 1" });
  expect(another).toHaveBeenCalledTimes(1);
  expect(ben.another).not.toHaveBeenCalled();
});

/**
 * A page that nobody sees asks nothing as it hears of another reader, and is over as soon as it is seen.
 *
 * Scenario: Ada's window is hidden. Ben signs in in another, and an hour passes. Then hers is shown.
 *
 * Expected behavior:
 * - nothing is asked while it is hidden;
 * - as it is shown the page is over.
 */
test("a hidden page that hears of another reader asks nothing until it is shown", async () => {
  const { asked, server, another } = open();
  await passes(0);
  asked();
  page.turns("hidden");
  server.whose = BEN;
  says(PAGES, BEN);
  await passes(360 * EVERY);
  expect([asked(), another.mock.calls.length]).toEqual([[], 0]);
  page.turns("visible");
  await passes(0);

  expect(another).toHaveBeenCalledTimes(1);
});

/** What a page of these tests is drawn from: whose it is, by their actor's id. */
interface Facts {
  readonly of: string;
}

/** Does nothing, of what no test here calls. */
function nothing(): void {
  // nobody is signed out, and no page is asked to be read again
}

/** Returns what a page is drawn from for somebody. */
function factsOf({ actor }: Whose): Facts {
  return { of: actor };
}

/** Returns what reads a page for whoever `signedIn` says. */
function readsFor(signedIn: () => Whose): (another: () => void) => Again<Facts> {
  return (another) => {
    const calls = {
      who: () => Promise.resolve({ whose: signedIn(), facts: factsOf(signedIn()) }),
      whole: () => Promise.resolve({ kind: "read", facts: factsOf(signedIn()), place: 1 } as const),
      place: () => Promise.resolve(1),
      looksAgain: nothing,
      signedOut: nothing,
      another,
    };
    return new Again(calls, { of: "nobody" });
  };
}

/**
 * A page is made anew for another reader, with nothing that it held for the last.
 *
 * Scenario: Ada has a page open and wrote something in it, which the page holds. Ben signs in in another window, and
 * a page of his says so.
 *
 * Expected behavior:
 * - Ada's page is hers, with her words;
 * - then a page of Ben's stands in its place, which holds no words.
 */
test("a page is made anew for another reader, and holds nothing of the last", async () => {
  let whose = ADA;
  const drawn: { of: string; words: string }[] = [];
  const write: ((words: string) => void)[] = [];
  /** Keeps what it is drawn from and what it holds, and draws nothing. */
  function Writes({ port }: { readonly port: Facts }): null {
    const [words, setWords] = useState("");
    drawn.push({ of: port.of, words });
    write.push(setWords);
    return null;
  }
  await drawing()(
    createElement(ForEachReader<Facts>, { reads: readsFor(() => whose), page: Writes }),
  );
  await meanwhile(() => passes(0));
  await does(() => write.at(-1)?.("Mind the lag."));
  const adas = drawn.at(-1);
  whose = BEN;
  says(PAGES, BEN);
  await meanwhile(() => passes(0));
  await meanwhile(() => passes(0));

  expect([adas, drawn.at(-1)]).toEqual([
    { of: "a-ada", words: "Mind the lag." },
    { of: "a-ben", words: "" },
  ]);
});
