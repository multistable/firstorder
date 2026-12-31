// SPDX-License-Identifier: Apache-2.0
// Which page a link may lead to. The compiler holds it: `tsc` reads this file as it reads the app, and
// refuses a mark `@ts-expect-error` whose line has no error.
import { expect, test } from "vitest";

import { overviewOf } from "../src/pages/overview/adapter/adapter.ts";
import { pieceOf } from "../src/pages/piece/adapter/adapter.ts";
import { sender } from "../src/shell/calls.ts";
import { addressOf, type WordsOf } from "../src/shell/link.ts";

/**
 * No link leads to the page of a piece while its adapter lacks a fact or an act.
 *
 * Scenario: the address of a piece's page is asked for, in code that the compiler is to refuse.
 *
 * Expected behavior:
 * - the compiler refuses the pattern, since the page's folder gives it as not built;
 * - the address itself is filled as the table has it, its key escaped, for the day that the page is
 *   built.
 */
test("no link leads to a page that is not built", () => {
  // @ts-expect-error -- the page of a piece is not built, so its pattern is none that a link may take
  expect(addressOf("/pieces/:piece", { piece: "PLT 28" })).toBe("/pieces/PLT%2028");
});

/**
 * An address holds each word that its pattern names, and no other.
 *
 * Scenario: the words of a pattern that names a plan and a piece are given: both; the plan alone; and,
 * for a pattern that names a piece, a key. The last two are code that the compiler is to refuse.
 *
 * Expected behavior:
 * - the compiler takes the two words, by their names in the pattern;
 * - it refuses the words that lack one, and those that give one by another name.
 */
test("an address with a word missing does not compile", () => {
  const both: WordsOf<"/plans/:plan/pieces/:piece"> = { plan: "PLT-7", piece: "PLT-28" };
  // @ts-expect-error -- the pattern names a piece too
  const one: WordsOf<"/plans/:plan/pieces/:piece"> = { plan: "PLT-7" };
  // @ts-expect-error -- the pattern names a piece, and no key
  const other: WordsOf<"/pieces/:piece"> = { key: "PLT-28" };

  expect([both, one, other].map((words) => Object.keys(words))).toEqual([
    ["plan", "piece"],
    ["plan"],
    ["key"],
  ]);
});

/**
 * The piece's adapter gives no port without what the server does not answer, nor does Overview's.
 *
 * Scenario: each is called as a page built for a reader would call it: the piece's with nothing for what it
 * lacks, and Overview's with the projects alone, in code that the compiler is to refuse. No server is there
 * to answer it.
 *
 * Expected behavior:
 * - the compiler refuses each call, so that no page can be drawn by it until it lacks nothing;
 * - the call that is made all the same is refused, in the words of the TypeScript client.
 */
test("the adapter gives no port while it lacks something", async () => {
  const nowhere = { url: "nowhere" };
  const at = { org: "quillmoor", piece: "PLT-28", now: "2026-12-10T14:20:00Z" };
  const refused = {
    kind: "refused",
    refused: {
      message:
        "The call holds what no request of HTTP can carry to its endpoint, so nothing was sent.",
    },
  };

  // @ts-expect-error -- it lacks facts and acts, which the app has no value for
  await expect(pieceOf(nowhere, at, sender())).resolves.toEqual(refused);
  // @ts-expect-error -- as above, but for the projects, by which it reads
  await expect(overviewOf(nowhere, at, sender(), { projects: [] })).resolves.toEqual(refused);
});
