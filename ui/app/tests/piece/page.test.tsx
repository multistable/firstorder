// SPDX-License-Identifier: Apache-2.0
// The page of a piece, held to its signed boards by its markup, and what the page adds to them once its
// reader opens something.
import { expect, test } from "vitest";

import {
  answered,
  brief,
  paused,
  quarantined,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import { boardAt, pageAs, wordsOf } from "../helpers/markup.ts";
import { framed, still } from "../helpers/piece.tsx";

/** Each state that was signed at both widths, by its board. */
const STATES = [
  ["piece-16-question", question],
  ["piece-24-waiting", waiting],
  ["piece-26-brief", brief],
  ["piece-30-paused", paused],
  ["piece-34-quarantined", quarantined],
  ["piece-36-answered", answered],
] as const;

/**
 * Each state of a piece's page is drawn as its signed board draws it, at both widths.
 *
 * Scenario: each of the six states that were signed at a desk and on a phone is drawn from the data of
 * its board, at both sizes.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other.
 */
test.for(STATES)("%s is drawn as its signed board draws it", ([board, port]) => {
  expect(pageAs(framed(port, "desk"))).toEqual(boardAt(board, 1440));
  expect(pageAs(framed(port, "phone"))).toEqual(boardAt(board, 390));
});

/**
 * A piece that its reader took over is drawn as its signed board draws it.
 *
 * Scenario: the state, which was signed at a desk alone, is drawn from the data of its board.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other.
 */
test("a piece taken over is drawn as its signed board draws it", () => {
  expect(pageAs(framed(takenOver, "desk"))).toEqual(boardAt("piece-32-taken-over", 1440));
});

/**
 * On a phone, what the page leaves out at first is what the board of the desk draws there.
 *
 * Scenario: the paused piece is drawn on a phone with its earlier lines and its checks opened.
 *
 * Expected behavior:
 * - its first line and its three checks are the desk's, and stand in the desk's words.
 */
test("a phone opens what the board of the desk draws", () => {
  const shut = wordsOf(framed(paused, "phone"));
  const opened = wordsOf(framed(paused, "phone", still({ earlier: true, proof: true })));

  const lines = ["Running the migration on the replica 10\u00A0Dec\u00A016:10"];
  const checks = ["the billing tests on 17 passed", "billing read-only under a minute pending"];
  expect([...lines, ...checks].filter((words) => shut.includes(words))).toEqual([]);
  expect([...lines, ...checks].filter((words) => !opened.includes(words))).toEqual([]);
});

/**
 * An unfolded brief is drawn whole, with no press beside it, as the board of a brief to accept draws one.
 *
 * Scenario: the paused piece is drawn with its brief unfolded.
 *
 * Expected behavior:
 * - the brief's opening and what follows it are one text;
 * - the press that unfolded it is gone.
 */
test("an unfolded brief is one text", () => {
  const page = pageAs(framed(paused, "desk", still({ brief: true })));

  expect(page).toContain(
    '"Move the billing service\'s writes from its Postgres 15 primary to billing-17, the 17 replica that already follows it. The boards draw no more of this brief."',
  );
  expect(page).not.toContain('"more"');
});

/**
 * A refusal stands where its act was taken, and says what the server wrote and no word of the page's.
 *
 * Scenario: the page is drawn four times with one refusal: of an act of the head, of an answer, of the
 * second step of Close and of a comment.
 *
 * Expected behavior:
 * - each page holds one alert more than the page without it, whose words are the refusal's own;
 * - each stands after the last thing that its act's place holds, or before the two presses of Close's
 *   second step.
 */
test("a refusal says the server's words, where the act was taken", () => {
  const refused = {
    message: "The ask is settled already.",
    code: "already_settled",
    class: "conflict",
    retryable: false,
    fix: "Read the card again.",
  };
  const alert = [
    "div role=alert",
    "div .k-problem",
    "div .k-problem-head",
    "span .k-problem-title",
    '"The ask is settled already."',
    "span .k-problem-meta",
    '"conflict · already_settled · retryable: no"',
    "span .k-problem-fix",
    '"Read the card again."',
  ];
  const before = (["head", "ask", "closing", "comment"] as const).map((at) => {
    const closing = at === "closing";
    const without = pageAs(framed(question, "desk", still({ closing })));
    const page = pageAs(framed(question, "desk", still({ closing }, { at, refused })));
    const stands = page.indexOf("div role=alert");
    expect(page.toSpliced(stands, alert.length)).toEqual(without);
    expect(page.slice(stands, stands + alert.length)).toEqual(alert);
    return [at, page[stands - 1], page[stands + alert.length]];
  });

  expect(before).toEqual([
    ["head", '"More"', "div .grid"],
    ["ask", '"By the day they were made"', "p .k-text-m .now"],
    ["closing", "textarea .k-input .k-input--multi rows=2", "div .k-preview-acts"],
    ["comment", '"Send"', "aside .col"],
  ]);
});
