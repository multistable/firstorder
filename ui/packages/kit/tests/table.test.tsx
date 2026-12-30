// SPDX-License-Identifier: Apache-2.0
// The area `table` of the kit, held to the signed boards by its markup.
import { expect, test } from "vitest";

import { type CheckRow, CheckTable, EvidenceTable, NamedFacts } from "../src/table/index.ts";
import { boards, parts } from "./helpers/page.ts";

/** The owner, the engineer and the money of each piece that the boards draw at both widths. */
const PIECES = [
  ["Dara Quinn", "Tomás Reyes", "$6\u00A0of\u00A0$30"],
  ["Dara Quinn", "Tomás Reyes", "$8\u00A0of\u00A0$30"],
  ["Dara Quinn", "Priya Lund", "$0\u00A0of\u00A0$30"],
  ["Mira Okafor", "Tomás Reyes", "$0\u00A0of\u00A0$60"],
  ["Mira Okafor", "Jun Hale", "$110\u00A0of\u00A0$120"],
  ["Mira Okafor", "Jun Hale", "$54\u00A0of\u00A0$120"],
  ["Priya Lund", "Priya Lund", "$19\u00A0of\u00A0$60"],
] as const;

/** Returns the facts of a piece, each under its name. */
function named([owner, engineer, money]: readonly [string, string, string]): {
  readonly name: string;
  readonly says: string;
}[] {
  return [
    { name: "Owner", says: owner },
    { name: "Engineer", says: engineer },
    { name: "Money", says: money },
  ];
}

/** Returns a piece's three checks, the second of which stands as given. */
function checks(second: string): readonly CheckRow[] {
  return [
    { check: "the billing tests on 17", stands: "passed" },
    { check: "billing read-only under a minute", stands: second },
    {
      check: "billing answers on 17 with its replication lag under a minute at peak",
      stands: "pending",
    },
  ];
}

/** What the answer of the answered piece rests on. */
const EVIDENCE = [
  "queries/refunds_by_settled_day.sql",
  "the billing store's refunds table, read at 15:04",
  "finance's sheet for December, rows 214 to 231",
];

/**
 * Every table of the signed boards is the kit's.
 *
 * Scenario: the facts of each piece are drawn at a desk's width, that of the piece taken over among
 * them, which was signed at a desk alone; and with them the evidence that the boards draw and the
 * checks, whose second is pending on one board and running on another.
 *
 * Expected behavior:
 * - the kit's tables and the boards' are the same, and neither has one that the other lacks.
 */
test("every table is drawn as the signed boards draw it", () => {
  const drawn = parts([
    ...[...PIECES, ["Mira Okafor", "Tomás Reyes", "$14\u00A0of\u00A0$60"] as const].map((piece) => (
      <NamedFacts key={piece.join(" ")} width="desk" facts={named(piece)} />
    )),
    <CheckTable key="pending" checks={checks("pending")} />,
    <CheckTable key="running" checks={checks("running")} />,
    <EvidenceTable key="evidence" evidence={EVIDENCE} />,
  ]);

  expect(drawn).toEqual(boards("k-table"));
});

/**
 * On a phone a piece's facts are the row of the signed boards, each name over its fact.
 *
 * Scenario: the facts of each piece that was signed on a phone are drawn at a phone's width.
 *
 * Expected behavior:
 * - the kit's rows and the boards' are the same, and neither has one that the other lacks.
 */
test("a piece's facts on a phone are drawn as the signed boards draw them", () => {
  const drawn = parts(
    PIECES.map((piece) => <NamedFacts key={piece.join(" ")} width="phone" facts={named(piece)} />),
  );

  expect(drawn).toEqual(boards("row").filter((markup) => markup.startsWith("<dl")));
});
