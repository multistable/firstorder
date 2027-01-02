// SPDX-License-Identifier: Apache-2.0
// Overview as a reader has it: drawn of a day that the app's adapter reads, and not of the boards' own data.
import { afterEach, expect, test, vi } from "vitest";

import { overviewOf } from "../../src/pages/overview/adapter/adapter.ts";
import { today, unfolded } from "../../src/pages/overview/invented.ts";
import { sender } from "../../src/shell/calls.ts";
import { linksOf, partsAs } from "../helpers/markup.ts";
import { framed, still } from "../helpers/overview.tsx";
import { pressesOf } from "../helpers/presses.ts";
import { CREDENTIALS } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";
import { listed, waiting, working } from "../helpers/work.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** An ask of each sort that the server may say waits, each with two answers to choose from. */
const EACH = ["signoff", "acceptance", "question", "held", "trial"].map((kind, at) =>
  waiting(at + 1, kind, {
    question: `This is the ${kind}.`,
    options: [
      { key: "night", text: "At night" },
      { key: "day", text: "By day" },
    ],
  }),
);

/** What answers a page on a day on which each of them waits, and a project has an open piece. */
const answers = working({ asks: EACH, cards: [listed(1, "platform", "needs_person")] });

/** Answers so too, but for the card of the acceptance, which a newer one wrote on, so that the server does not read it. */
const unread: typeof answers = (asked) => {
  const error = { code: "newer_card", class: "conflict", message: "Newer.", retryable: false };
  const isIts = asked.to === "GET /v1/orgs/quillmoor/cards/c-2";
  return isIts ? { ok: false, command: "show", error, next_actions: [] } : answers(asked);
};

/** Returns the page as the app reads it of a server that answers so, with every ask drawn. */
async function drawn(of: typeof answers): Promise<ReturnType<typeof framed>> {
  serve(of);
  const { first, calls } = overviewOf(CREDENTIALS, sender(), vi.fn<() => void>());
  await calls.who();
  const day = await calls.whole();
  const facts = day.kind === "read" ? day.facts : first;
  return framed({ ...facts, now: today.now }, "desk", still(unfolded));
}

/** Returns the words of each ask that a page draws, and whether it has room for an answer. */
function rowsOf(page: ReturnType<typeof framed>): [words: string | undefined, answers: boolean][] {
  return partsAs(page, "k-item").map((lines) => [
    lines.find((line) => line.startsWith('"This is')),
    lines.some((line) => line.includes("k-item-acts")),
  ]);
}

/**
 * The page that a reader has draws no press and no link that does nothing.
 *
 * Scenario: an ask of each sort that the server may say waits for the reader, and a project has an open piece. The
 * day is read as the app reads it, and every ask is drawn.
 *
 * Expected behavior:
 * - the presses are those of the sign-off and the acceptance, the two answers of the question, and the one under
 *   the asks;
 * - the held words and the trial, which no command answers, stand with their words and have no press;
 * - the links are that of Overview, and the key of each ask's piece, which leads to its page.
 */
test("the page of a reader has no press and no link that does nothing", async () => {
  const page = await drawn(answers);

  expect(pressesOf(page)).toEqual(["Sign off", "Accept", "At night", "By day", "Show fewer"]);
  expect(rowsOf(page)).toEqual([
    ['"This is the signoff."', true],
    ['"This is the acceptance."', true],
    ['"This is the question."', true],
    ['"This is the held."', false],
    ['"This is the trial."', false],
  ]);
  expect(linksOf(page)).toEqual([
    "/",
    "/pieces/QUI-1",
    "/pieces/QUI-2",
    "/pieces/QUI-3",
    "/pieces/QUI-4",
    "/pieces/QUI-5",
  ]);
});

/**
 * An acceptance of a piece that the server does not read is drawn with its words, and takes no yes.
 *
 * Scenario: the same day is read where the server refuses the card of the acceptance, which a newer one wrote on.
 *
 * Expected behavior:
 * - each ask is drawn with its words, in its place;
 * - the presses are those of the same day, but for the acceptance's, which has no room for any.
 */
test("an acceptance of a piece that is not read has its words and no press", async () => {
  const page = await drawn(unread);

  expect(pressesOf(page)).toEqual(["Sign off", "At night", "By day", "Show fewer"]);
  expect(rowsOf(page)).toEqual([
    ['"This is the signoff."', true],
    ['"This is the acceptance."', false],
    ['"This is the question."', true],
    ['"This is the held."', false],
    ['"This is the trial."', false],
  ]);
});
