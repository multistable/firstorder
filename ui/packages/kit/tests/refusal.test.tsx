// SPDX-License-Identifier: Apache-2.0
// The area `refusal` of the kit, held by its markup to the board of the design system that draws one:
// no signed screen draws a refusal.
import { expect, test } from "vitest";

import { Refusal, type RefusalDrawn, RefusalLine } from "../src/refusal/index.ts";
import { onPage, parts } from "./helpers/page.ts";
import { drawn, signed } from "./helpers/signed.ts";

/** The refusal that the board draws. */
const DRAWN: RefusalDrawn = {
  message: "The piece moved on before your answer arrived.",
  code: "stale_answer",
  class: "conflict",
  retryable: false,
  fix: "Next: read the piece again; its question has changed.",
};

/**
 * A refusal is drawn as the design system's board draws it.
 *
 * Scenario: the refusal of the board, a conflict that is not to be sent again, is drawn with the kit.
 *
 * Expected behavior:
 * - the board draws one refusal, and the kit's is the same.
 */
test("a refusal is drawn as the design system draws it", () => {
  const boards = onPage(signed("k-problem", "additions").map(({ markup }) => markup));

  expect(boards).toHaveLength(1);
  expect(parts([<Refusal key="refusal" refused={DRAWN} />])).toEqual(boards);
});

/**
 * A refusal says what the server wrote and nothing else, and is drawn as a failure where the program
 * failed or did not answer.
 *
 * Scenario: four refusals are drawn: one of each of the two classes that are the program's own fault,
 * one of an older program's, which gives no class, and one of whoever asked, where nothing answered.
 *
 * Expected behavior:
 * - each says its message, then the class, the code and whether to ask again as far as it has them, and
 *   no line for what it lacks;
 * - all but the older program's are drawn as failures.
 */
test("a refusal says no more than it was given, and a failure is drawn as one", () => {
  const said = [
    { message: "Try later.", code: "away", class: "transient", retryable: true },
    { message: "It failed.", code: "bug", class: "bug", retryable: false },
    { message: "It is taken.", code: "taken", retryable: false },
    { message: "Nothing answered." },
  ].map((refused) => drawn(<Refusal refused={refused} />));

  const fault = '<div class="k-problem k-problem--fault"><div class="k-problem-head">';
  expect(said).toEqual([
    `${fault}<span class="k-problem-title">Try later.</span></div><span class="k-problem-meta">transient · away · retryable: yes</span></div>`,
    `${fault}<span class="k-problem-title">It failed.</span></div><span class="k-problem-meta">bug · bug · retryable: no</span></div>`,
    '<div class="k-problem"><div class="k-problem-head"><span class="k-problem-title">It is taken.</span></div><span class="k-problem-meta">taken · retryable: no</span></div>',
    `${fault}<span class="k-problem-title">Nothing answered.</span></div></div>`,
  ]);
});

/** A refusal with the facts of its failure. */
const DETAILED: RefusalDrawn = {
  message: "It is paused already.",
  code: "already_paused",
  class: "conflict",
  retryable: false,
  details: { since: "11:34", by: "Jun Hale", reason: "The window is shut" },
};

/**
 * A refusal says its details beneath what else it says, each by its name.
 *
 * Scenario: a refusal with three details is drawn, and the same one with none.
 *
 * Expected behavior:
 * - the first is the second with one line more, its last, which says the three in their order.
 */
test("a refusal says its details beneath", () => {
  const { details: _details, ...bare } = DETAILED;
  const line =
    '<span class="k-problem-meta">since: 11:34 · by: Jun Hale · reason: The window is shut</span>';

  expect(drawn(<Refusal refused={DETAILED} />)).toBe(
    drawn(<Refusal refused={bare} />).replace(/<\/div>$/u, `${line}</div>`),
  );
});

/**
 * A refusal in a list is one line, with no box: the message, and the details and the code in small mono.
 *
 * Scenario: three refusals are drawn so: one with its details, one with a code alone, and one of whoever
 * asked, where nothing answered.
 *
 * Expected behavior:
 * - each is a paragraph in the style of an item's own line, whose first words are the message, in bold;
 * - after it stand the details and then the code, as far as it has them, and nothing of the page's own;
 * - each is an alert, so that a screen reader says it as it comes.
 */
test("a refusal in a list is a line in the place of the item's own", () => {
  const said = [
    DETAILED,
    { message: "It is taken.", code: "taken" },
    { message: "No answer." },
  ].map((refused) => drawn(<RefusalLine refused={refused} />));

  const line = '<p class="k-text-s now" role="alert">';
  expect(said).toEqual([
    `${line}<b>It is paused already.</b> <span class="k-mono-s note">since: 11:34 · by: Jun Hale · reason: The window is shut · already_paused</span></p>`,
    `${line}<b>It is taken.</b> <span class="k-mono-s note">taken</span></p>`,
    `${line}<b>No answer.</b></p>`,
  ]);
});
