// SPDX-License-Identifier: Apache-2.0
// Which page a link may lead to. The compiler holds it: `tsc` reads this file as it reads the app, and
// refuses a mark `@ts-expect-error` whose line has no error.
import { expect, test } from "vitest";

import { addressOf, type WordsOf } from "../src/shell/link.ts";

/**
 * A link leads to a page that is built, as that of a piece is, and none to one that is not.
 *
 * Scenario: the address of Overview is asked for, and that of a piece's page, and that of a project's, in code that
 * the compiler is to refuse.
 *
 * Expected behavior:
 * - the compiler takes the first two, and refuses the third, since the page's folder gives it as not built;
 * - each address is filled as the table has it, its key escaped, the third for the day that its page is built.
 */
test("no link leads to a page that is not built", () => {
  expect(addressOf("/", {})).toBe("/");
  expect(addressOf("/pieces/:piece", { piece: "PLT 28" })).toBe("/pieces/PLT%2028");
  // @ts-expect-error -- the page of a project is not built, so its pattern is none that a link may take
  expect(addressOf("/projects/:project", { project: "b 7" })).toBe("/projects/b%207");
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
