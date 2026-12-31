// SPDX-License-Identifier: Apache-2.0
// The kit's own layout, held to the parts that it lays out, by the classes that they write out.
import { readdirSync, readFileSync } from "node:fs";

import { expect, test } from "vitest";

/** The kit's sources. */
const SOURCES = new URL("../src/", import.meta.url);

/** The sheets that the kit is drawn with: the design system's, then the kit's own. */
const SHEETS = ["../../../design-system/page/firstorder.css", "../src/layout.css"].map((sheet) =>
  readFileSync(new URL(sheet, import.meta.url), "utf8"),
);

/** What a `className` is given: words in quotes, or an expression, in braces that go two deep at the most. */
const GIVEN = /className=(?:"([^"]*)"|\{((?:[^{}]|\{[^{}]*\})*)\})/gu;

/** What holds quotes in an expression and no class: a call with what it is given, and what a value is compared with. */
const NO_CLASS = /\w\([^()]*\)|[=!]==\s*"[^"]*"/gu;

/** A hole of a template whose every word in quotes brings its own space, as `${lit ? " lit" : ""}`: what it holds is joined to nothing. */
const SPACED = /\$\{(?:[^"}]*"(?: [^"]*|[^"]* )?")+[^"}]*\}/gu;

/** A word of a template that is joined to a hole, as `k-x-${y}`: neither half is a class. */
const JOINED = /[^\s`]+\$\{[^}]*\}[^\s`]*|\$\{[^}]*\}[^\s`]+/gu;

/** Returns each class that a source writes out in a `className`: in quotes, alone or in an expression, or in a template. */
function classesIn(source: string): string[] {
  return [...source.matchAll(GIVEN)].flatMap(([, alone = "", given = ""]) => {
    const expression = given
      .replaceAll(NO_CLASS, " ")
      .replaceAll(SPACED, " $& ")
      .replaceAll(JOINED, " ");
    const quoted = [...expression.matchAll(/"([^"]*)"/gu)].map(([, words = ""]) => words);
    const fixed = [...expression.matchAll(/`([^`]*)`/gu)].map(([, words = ""]) =>
      words.replaceAll(/\$\{[^}]*\}/gu, " "),
    );
    return [alone, ...quoted, ...fixed].join(" ").split(/\s+/u).filter(Boolean);
  });
}

/** Returns each of these classes that no rule of a sheet names, wherever in its selector. */
function undrawn(classes: readonly string[]): string[] {
  return classes.filter(
    (name) => !SHEETS.some((sheet) => new RegExp(String.raw`\.${name}(?![\w-])`, "u").test(sheet)),
  );
}

/** A source for each form that a class is written out in, each with one class of no sheet. */
const PLANTED = [
  '<p className="of-quotes row" />',
  '<p className={`of-template ${styled("s")} k-x-${lit ? "l" : "m"}`} />',
  '<p className={lit ? "of-choice row" : "row"} />',
  '<p className={`${width === "desk" ? "of-hole" : "row"} now`} />',
  '<p className={`row${lit ? " of-space" : ""}`} />',
];

/**
 * Each class that a part writes out in its `className` has a rule in the design system's sheet or in the kit's.
 *
 * Scenario: the kit's sources are read, and five planted ones, one for each form that a class is written
 * out in, the last of them a class whose space stands inside a hole. Left out is a class that a constant,
 * a function or a prop gives, one that is joined from two words, as `k-tone-` and a tone, and an
 * expression whose braces go three deep. Whether the rule reaches the part where it stands is not asked.
 *
 * Expected behavior:
 * - the parts write classes in each of the first four forms, and each class that is read has a rule;
 * - of each planted source the one class that no sheet has is found, and nothing that is no class.
 */
test("each class that a part writes out in its className has a rule in the design system's sheet or in the kit's", () => {
  const written = readdirSync(SOURCES, { recursive: true, encoding: "utf8" })
    .filter((file) => file.endsWith(".tsx"))
    .flatMap((file) => classesIn(readFileSync(new URL(file, SOURCES), "utf8")));

  const oneOfEach = ["row", "k-inline", "k-problem--fault", "k-display-l"];
  expect(written).toEqual(expect.arrayContaining(oneOfEach));
  expect(undrawn(written)).toEqual([]);
  expect(undrawn(PLANTED.flatMap((source) => classesIn(source)))).toEqual([
    "of-quotes",
    "of-template",
    "of-choice",
    "of-hole",
    "of-space",
  ]);
});
