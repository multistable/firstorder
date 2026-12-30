// SPDX-License-Identifier: Apache-2.0
// Where a page's markup departs from its signed board's, since a rule asks for other markup than the
// board was drawn with. The two are drawn alike, so the pictures are still held. The list is short,
// and each entry was shown to the maintainer: a difference that no entry names is refused.
import { type DefaultTreeAdapterMap, parseFragment } from "parse5";

import type { Part } from "./look.ts";

/** A departure: the markup that the board draws, the page's, and the rule that asks for it. */
export interface Departure {
  /**
   * What the board draws: an element with these classes and these attributes, whatever else it has.
   * An attribute given as `…` may hold anything.
   */
  readonly board: string;
  /**
   * What the page draws in its place, with every class that the board's element has. An attribute
   * that both name is the board's own, and one that this leaves out is not on the page.
   */
  readonly page: string;
  readonly rule: string;
  readonly reason: string;
}

/** Every departure. */
export const DEPARTURES: readonly Departure[] = [
  {
    board: '<a class="k-link" href="…" aria-expanded="…">',
    page: '<button class="k-link" type="button" aria-expanded="…">',
    rule: "DS-KIT-008",
    reason: "a press that unfolds something where it stands is a button, drawn as a link",
  },
  {
    board: '<a class="k-link" href="#earlier">',
    page: '<button class="k-link" type="button">',
    rule: "DS-KIT-008",
    reason: "the press that brings the earlier events in where they stand is a button too",
  },
  {
    board: '<a class="k-tab" href="…" aria-selected="true">',
    page: '<a class="k-tab" href="…" aria-current="page">',
    rule: "WAI-ARIA 1.2, aria-selected",
    reason: "a link has no selected state; the place where the reader stands is the current page",
  },
  {
    board: '<a class="k-tab" href="…" aria-selected="false">',
    page: '<a class="k-tab" href="…">',
    rule: "WAI-ARIA 1.2, aria-selected",
    reason:
      "a link has no selected state, and a place where the reader does not stand says nothing",
  },
];

/** What the list reads of an element, its own or a board's: what it is called, its classes and its attributes. */
interface Markup {
  readonly element: string;
  readonly classes: readonly string[];
  readonly attributes: Readonly<Record<string, string>>;
}

/** Whatever an attribute holds. */
const ANY = "…";

/** A departure's markup that is no element. */
export class Unreadable extends Error {}

/** Reads the one element of a departure's markup. */
function read(text: string): Markup {
  const [node] = parseFragment(text).childNodes;
  if (node === undefined || !("tagName" in node)) {
    throw new Unreadable(text);
  }
  const { tagName, attrs }: DefaultTreeAdapterMap["element"] = node;
  const classes = attrs.find(({ name }) => name === "class")?.value.split(" ") ?? [];
  const rest = attrs.filter(({ name }) => name !== "class");
  return {
    element: tagName,
    classes,
    attributes: Object.fromEntries(rest.map(({ name, value }) => [name, value])),
  };
}

/** Every departure, read. */
const READ = DEPARTURES.map(({ board, page }) => ({ board: read(board), page: read(page) }));

/** Returns the place in the list of the departure that a board's part makes, or -1 where it makes none. */
export function departs({ element, classes, attributes }: Markup | Part): number {
  return READ.findIndex(
    ({ board }) =>
      board.element === element &&
      board.classes.every((name) => classes.includes(name)) &&
      Object.entries(board.attributes).every(([name, value]) =>
        value === ANY ? name in attributes : attributes[name] === value,
      ),
  );
}

/**
 * Returns a board's part as a page is to draw it: the part itself, but where it makes a departure. It is
 * asked of a board alone, never of a page, which is held as it is drawn. A part is what the browser drew,
 * or an element that was parsed: whatever else it says of itself stays.
 */
export function expected<Drawn extends Markup>(part: Drawn): Drawn {
  const departure = READ[departs(part)];
  if (departure === undefined) {
    return part;
  }
  const { board, page } = departure;
  const kept = Object.entries(part.attributes).filter(
    ([name]) => !(name in board.attributes) || name in page.attributes,
  );
  const given = Object.entries(page.attributes).filter(([, value]) => value !== ANY);
  return {
    ...part,
    element: page.element,
    attributes: Object.fromEntries([...kept, ...given]),
  };
}

/** A change of a board's markup into the page's, as the browser makes it: what it finds, and what it puts in its place. */
export interface Change {
  readonly selector: string;
  readonly element: string;
  readonly without: readonly string[];
  readonly given: readonly (readonly [name: string, value: string])[];
}

/** The departures as the browser makes them in a drawn board, in their order. */
export const CHANGES: readonly Change[] = READ.map(({ board, page }) => ({
  selector: [
    board.element,
    ...board.classes.map((name) => `.${name}`),
    ...Object.entries(board.attributes).map(([name, value]) =>
      value === ANY ? `[${name}]` : `[${name}="${value}"]`,
    ),
  ].join(""),
  element: page.element,
  without: Object.keys(board.attributes).filter((name) => !(name in page.attributes)),
  given: Object.entries(page.attributes).filter(([, value]) => value !== ANY),
}));
