// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). How the render reads the list of what is
// known and not mended yet, and what it makes of the faults that a page found: faults and entries are
// planted here, and no browser starts.
import { expect, test } from "vitest";

import { boards } from "../../src/files.ts";
import { entries, judged, type Known, UnreadList } from "../../src/render/known.ts";
import { committed, ROOT } from "../helpers/repository.ts";

const OVERLAP = { path: "a.dc.html", says: 'overlap 12×17: span "one" / button ""' };
const TARGET = {
  path: "a.dc.html",
  says: 'phone-targets: a target of 59×17 px, under 44: button "11 landed"',
};

/** Returns an entry of the list for a rule, on the board of the faults above unless another is given. */
function entry(rule: string, count: number, path = "a.dc.html"): Known {
  return { rule, path, count, reason: "it waits" };
}

/** The boards that the repository holds, by their paths. */
const BOARDS = new Set(boards(ROOT).map(({ path }) => path));

/** Returns whether an entry is the render's, and names no board that stands. */
function stray({ rule, path }: Known): boolean {
  return rule.startsWith("render/") && !BOARDS.has(path);
}

/**
 * A fault that the list names is held back and told as known, and any other is left.
 *
 * Scenario: a board has two overlaps and a target too small; the list names the two overlaps, and
 * then nothing.
 *
 * Expected behavior:
 * - the overlaps are known, each with the entry's reason, the target is left, and no entry is stale;
 * - with no entry, each fault is left.
 */
test("a fault that the list names is held back and told as known", () => {
  const found = [OVERLAP, TARGET, OVERLAP];

  expect(judged(found, [entry("render/overlap", 2)])).toEqual({
    left: [TARGET],
    known: [
      { ...OVERLAP, reason: "it waits" },
      { ...OVERLAP, reason: "it waits" },
    ],
    stale: [],
  });
  expect(judged(found, [])).toEqual({ left: found, known: [], stale: [] });
});

/**
 * One fault more than an entry's count leaves them all, since nobody can say which is the new one.
 *
 * Scenario: a board has two overlaps, and its entry names one.
 *
 * Expected behavior:
 * - both are left, neither is known, and the entry is not stale.
 */
test("one fault more than an entry's count leaves them all", () => {
  expect(judged([OVERLAP, OVERLAP], [entry("render/overlap", 1)])).toEqual({
    left: [OVERLAP, OVERLAP],
    known: [],
    stale: [],
  });
});

/**
 * An entry that names more than there is to find is stale, and is told with what mends it.
 *
 * Scenario: a board has one overlap, and its entry names two; a second entry names the overlap
 * again; a third names a target that is gone; and a fourth is of the door's own rules.
 *
 * Expected behavior:
 * - the overlap is known;
 * - the first entry is told to say one, and the second and the third to go;
 * - nothing is said of the fourth, which `verify` counts.
 */
test("an entry that names more than there is to find is stale", () => {
  const list = [
    entry("render/overlap", 2),
    entry("render/overlap", 1),
    entry("render/phone-targets: a target of", 1),
    entry("STRUCT-001", 1),
  ];

  expect(judged([OVERLAP], list)).toEqual({
    left: [],
    known: [{ ...OVERLAP, reason: "it waits" }],
    stale: [
      {
        says: "the entry of `render/overlap` in `a.dc.html` names 2, and there are 1",
        help: "set its `count` to 1",
      },
      {
        says: "the entry of `render/overlap` in `a.dc.html` names 1, and there are 0",
        help: "take the entry out",
      },
      {
        says: "the entry of `render/phone-targets: a target of` in `a.dc.html` names 1, and there are 0",
        help: "take the entry out",
      },
    ],
  });
});

/**
 * An entry names a fault of its own kind on its own board alone.
 *
 * Scenario: for a fault of each form that the page says one in (a measure, a measure after "by" or a
 * comma, what it is of in quotes or brackets, a colon, a colon with more words before the measure),
 * an entry is judged by the whole of its opening words; then entries by a part of them, by nothing,
 * by another board, and by no `render/`. One part, `phone-targets`, opens the faults of two checks.
 *
 * Expected behavior:
 * - the whole of the opening words holds each fault back;
 * - each of the others leaves its fault, and `phone-targets` leaves a target's and a field's.
 */
test("an entry names a fault of its own kind on its own board alone", () => {
  const forms = [
    ["overlap", ' 12×17: span "one" / button ""'],
    ['a line opens with a bare "·"', ': span "one"'],
    ["past a phone's frame's right edge", ' by 1 px: button ""'],
    ["a tile, narrower than its least width", ', 165 of 172 px: article "one"'],
    ["an id on two lines", ', "OR-129": span "one"'],
    ["the mono face joins letters", ' (font-variant-ligatures: normal): span "one"'],
    ["cut off sideways", ': a "11 landed"'],
    ["fonts not loaded", ": Azeret Mono, B612"],
    ["phone-targets: a target of", ' 59×17 px, under 44: button "one"'],
    ["phone-targets: a field's text of", ' 14 px, under 16: textarea "one"'],
  ] as const;
  const whole = forms.map(
    ([kind, rest]) =>
      judged([{ path: "a.dc.html", says: kind + rest }], [entry(`render/${kind}`, 1)]).left,
  );
  const cut = { path: "a.dc.html", says: 'cut off sideways, by an ellipsis: span "one"' };
  const field = {
    path: "a.dc.html",
    says: 'phone-targets: a field\'s text of 14 px, under 16: textarea "one"',
  };
  const others = [
    judged([TARGET], [entry("render/phone-targets", 1)]).left,
    judged([field], [entry("render/phone-targets", 1)]).left,
    judged([field], [entry("render/phone-targets: a target of", 1)]).left,
    judged([cut], [entry("render/cut off", 1)]).left,
    judged([cut], [entry("render/cut off sideways", 1)]).left,
    judged([cut], [entry("render/", 1)]).left,
    judged([OVERLAP], [entry("render/overlap", 1, "b.dc.html")]).left,
    judged([OVERLAP], [entry("overlap", 1)]).left,
  ];

  expect(whole).toEqual(forms.map(() => []));
  expect(others).toEqual([[TARGET], [field], [field], [cut], [cut], [cut], [OVERLAP], [OVERLAP]]);
});

/**
 * The list is read an entry at a time, and an entry holds its four fields and no other.
 *
 * Scenario: a list of two entries is read, with comments and an escaped quote; then an empty one;
 * then an entry with no reason, and one with a field that no entry has.
 *
 * Expected behavior:
 * - the two entries are read, field by field, and the empty list has none;
 * - each of the last two is refused, by the name of the field.
 */
test("the list is read an entry at a time", () => {
  const one = '[[known]]\nrule = "render/overlap"\npath = "a"\ncount = 2\n';
  const text = `# a head\n\n${one}reason = "a \\"press\\""\n\n[[known]]\nrule = "B"\npath = "b"\ncount = 1\nreason = "b"\n`;

  expect(entries(text)).toEqual([
    { rule: "render/overlap", path: "a", count: 2, reason: 'a "press"' },
    { rule: "B", path: "b", count: 1, reason: "b" },
  ]);
  expect(entries("# a head\n")).toEqual([]);
  expect(() => entries(one)).toThrow("reason");
  expect(() => entries(`${one}reason = "a"\nwhen = "b"\n`)).toThrow("when");
});

/**
 * A line that is not of the list's form is refused by its number, so that no entry is passed over.
 *
 * Scenario: the second line of a list is a field before any entry, a text in single quotes, a
 * comment after a value, or the header of another table.
 *
 * Expected behavior:
 * - each is refused, by the number of its line.
 */
test.each(['# a\nrule = "a"', "[[known]]\nrule = 'a'", "[[known]]\ncount = 1 # a", "#\n[a]"])(
  "a line that is not of the list's form is refused by its number",
  (text) => {
    expect(() => entries(text)).toThrow(
      new UnreadList("`known.toml:2` is not of the form that the file's head shows"),
    );
  },
);

/**
 * The committed list is one that the render reads, and each of its entries is of a board that stands.
 *
 * Scenario: the repository's list is read, and the path of each entry of the render's is looked for
 * among the boards; then an entry of the render's, and one of the door's, for a path that is no board's.
 *
 * Expected behavior:
 * - no entry of the committed list names a path that is no board's;
 * - of the two planted, the render's is found, and the door's is not.
 */
test("the committed list names boards that stand", () => {
  expect(entries(committed("known.toml")).filter((one) => stray(one))).toEqual([]);
  expect([entry("render/overlap", 1), entry("STRUCT-001", 1)].map((one) => stray(one))).toEqual([
    true,
    false,
  ]);
});
