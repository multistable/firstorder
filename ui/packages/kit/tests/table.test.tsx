// SPDX-License-Identifier: Apache-2.0
// The area `table` of the kit, held to the signed boards by its markup.
import { expect, test } from "vitest";

import {
  type CheckRow,
  CheckTable,
  EvidenceTable,
  NamedFacts,
  type WorkRow,
  WorkTable,
} from "../src/table/index.ts";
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

/** The projects of Overview's boards, each with how many of its pieces wait, are worked, need a person and are landing. */
const WORK = {
  yours: [
    ["Platform", 4, 3, 3, 2],
    ["Storefront", 2, 2, 3, 2],
    ["Insights", 1, 1, 1, 0],
  ],
  calm: [
    ["Platform", 1, 3, 1, 3],
    ["Storefront", 3, 1, 1, 0],
    ["Insights", 0, 1, 0, 0],
  ],
  paused: [
    ["Storefront", 5, 0, 2, 2],
    ["Insights", 2, 0, 1, 0],
  ],
} as const;

/** The heads of the columns that they are counted in. */
const HEADS = ["Waiting", "Working", "Needs a person", "Landing"];

/** Returns the rows of a table of projects, whose need of a person is the reader's own on the board `yours`. */
function rows(board: keyof typeof WORK): readonly WorkRow[] {
  return WORK[board].map(([name, waiting, working, person, landing]) => ({
    id: name,
    name,
    href: `#page-project/${name.toLowerCase()}`,
    counts: [
      { count: waiting, words: `${String(waiting)}\u00A0waiting`, yours: false },
      { count: working, words: `${String(working)}\u00A0working`, yours: false },
      {
        count: person,
        words: `${String(person)}\u00A0${person === 1 ? "needs" : "need"} a person`,
        yours: board === "yours",
      },
      { count: landing, words: `${String(landing)}\u00A0landing`, yours: false },
    ],
  }));
}

/**
 * Every table of the signed boards is the kit's.
 *
 * Scenario: the facts of each piece are drawn at a desk's width, that of the piece taken over among
 * them, which was signed at a desk alone; and with them the evidence that the boards draw and the
 * checks, whose second is pending on one board and running on another. Then the three tables of projects
 * are drawn at both widths: one with counts in amber, one with a project of one count alone, and one that
 * lacks a project.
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
    ...(["yours", "calm", "paused"] as const).flatMap((board) =>
      (["desk", "phone"] as const).map((width) => (
        <WorkTable key={board + width} width={width} heads={HEADS} rows={rows(board)} />
      )),
    ),
  ]);

  expect(drawn).toEqual(boards("k-table"));
});

/**
 * What holds the pieces is no link where it has no page to lead to, and its row is as it was else.
 *
 * Scenario: the projects of an ordinary day are drawn at both widths with no address.
 *
 * Expected behavior:
 * - each table is the one of the same projects with their addresses, but for the links, whose words stand.
 */
test("a project with no address is drawn by its name, with no link", () => {
  const drawn = (["desk", "phone"] as const).map((width) => {
    const [linked, plain] = [
      rows("yours"),
      rows("yours").map(({ href: _href, ...row }) => row),
    ].map((all) => parts([<WorkTable key={width} width={width} heads={HEADS} rows={all} />]));
    return [linked?.join("").replaceAll(/<\/?a(?: [^>]*)?>/gu, ""), plain?.join("")];
  });

  expect(drawn.map(([linked]) => linked)).toEqual(drawn.map(([, plain]) => plain));
  expect(drawn.flat().join("")).not.toContain("href");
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
