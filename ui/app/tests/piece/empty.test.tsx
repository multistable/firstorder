// SPDX-License-Identifier: Apache-2.0
// What the page of a piece leaves out where it holds nothing: a region that has a name, the column beside the
// work, the paragraph of the brief, and when an agent reads the reader's words.
import type { Width } from "firstorder-kit/text";
import { expect, test } from "vitest";

import { waiting } from "../../src/pages/piece/invented.ts";
import type { Piece, PiecePort, Standing } from "../../src/pages/piece/port.ts";
import { pageAs, partsAs } from "../helpers/markup.ts";
import { framed } from "../helpers/piece.tsx";

/** A piece in line of which nothing is known but its title: no brief, nobody who answers for it, no check, no money and nothing that happened. */
const { money: _money, ...known } = waiting.piece;
const BARE: Piece = {
  ...known,
  brief: { opens: "", rest: [] },
  owner: undefined,
  engineer: undefined,
  activity: [],
};

/** Each part that holds nothing then, by its line in the markup at each width where it stands by itself, and the least that it is drawn for. */
const PARTS: readonly (readonly [
  string,
  readonly Width[],
  RegExp,
  readonly Partial<PiecePort>[],
])[] = [
  [
    "the region of the work",
    ["desk", "phone"],
    /^section \.col aria-label=The work/u,
    [
      { piece: { ...BARE, activity: waiting.piece.activity } },
      { piece: { ...BARE, traced: true } },
      { piece: BARE, acts: { comment: () => Promise.resolve("done") } },
    ],
  ],
  [
    "the column beside it",
    ["desk"],
    /^aside \.col/u,
    [
      { piece: { ...BARE, owner: "Mira Okafor" } },
      { piece: { ...BARE, checks: [{ check: "the billing tests", stands: "passed" }] } },
    ],
  ],
];

/** How a piece stands whose agent was lost as it worked: nothing says what that agent does. */
const LOST: Standing = {
  kind: "working",
  turn: { stands: "lost", at: "2026-12-10T14:12:00Z" },
  checklist: undefined,
};

/** Returns how often a part stands on the page of a piece in line, and of the same piece at work, which is laid out as one screen. */
function stands(port: Partial<PiecePort>, width: Width, part: RegExp): number[] {
  const inLine = { ...waiting, acts: {}, ...port };
  const working = { ...inLine, piece: { ...inLine.piece, standing: LOST } };
  return [inLine, working].map(
    (one) => pageAs(framed(one, width)).filter((line) => part.test(line)).length,
  );
}

/**
 * A part of the page is drawn where it holds something, and else leaves no trace of itself.
 *
 * Scenario: a piece is drawn of which nothing is known but its title, in line, and at work with an agent that was
 * lost, so that no line says what it does; and then with each one thing for which a part is drawn: for the region of
 * the work something that happened, a trace, or the box of a comment; for the column beside it a name, or a check.
 *
 * Expected behavior:
 * - of the first the part is not on the page, in either way that the page is laid out;
 * - with any one of those things it is there once.
 */
test.for(PARTS)("%s is drawn where it holds something", ([, widths, part, least]) => {
  for (const width of widths) {
    expect(stands({ piece: BARE }, width, part)).toEqual([0, 0]);
    expect(least.map((port) => stands(port, width, part))).toEqual(least.map(() => [1, 1]));
  }
});

/** Returns the words of each paragraph that the page of a piece in line has in the style of what is read first. */
function paragraphs(piece: Piece, width: Width): string[] {
  const page = pageAs(framed({ ...waiting, acts: {}, piece }, width));
  return page.flatMap((line, at) => (line.startsWith("p .k-text-m") ? [page[at + 1] ?? ""] : []));
}

/**
 * A card with no text has no paragraph for its brief.
 *
 * Scenario: the piece of which nothing is known but its title is drawn at both widths, and with a brief of one
 * paragraph.
 *
 * Expected behavior:
 * - the page has one paragraph, which says that the piece waits, and with the brief one more, which is the brief.
 */
test("a piece with no brief has no empty paragraph", () => {
  const brief = { opens: "Move the writes.", rest: [] };

  for (const width of ["desk", "phone"] satisfies Width[]) {
    expect(paragraphs(BARE, width)).toEqual(['"Waiting"']);
    expect(paragraphs({ ...BARE, brief }, width)).toEqual(['"Waiting"', '"Move the writes."']);
  }
});

/**
 * Words that no agent comes to read are promised nothing.
 *
 * Scenario: a piece that the server says something of is drawn, and the same one where no comment brings an agent to it.
 *
 * Expected behavior:
 * - beside the comment's box of the first stands when its agent reads the words, and beside that of the second nothing.
 */
test("words that no agent comes to read are promised nothing", () => {
  const said = { kind: "said", says: "It waits." } as const;
  const helps = [said, { ...said, quiet: true } as const].map((standing) => {
    const page = framed({ ...waiting, piece: { ...waiting.piece, standing } }, "desk");
    return partsAs(page, "k-field-help");
  });

  expect(helps).toEqual([
    [["span .cell .k-field-help", '"Your words reach the agent when it next works."']],
    [["span .cell .k-field-help"]],
  ]);
});
