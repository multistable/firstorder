// SPDX-License-Identifier: Apache-2.0
// The data that the signed boards of a piece draw, as the page's port gives it: a port for each state.
// It is invented, and stands behind the page for the check alone.
import { EVERY_PLACE } from "../../shell/frame.tsx";
import type { Done } from "../../shell/port.ts";
import { AT_FIRST, type Held } from "./drawn.ts";
import type { Acts, Entry, May, Piece, PiecePort } from "./port.ts";

/** Does nothing, and says that it was done. */
function done(): Done {
  return Promise.resolve("done");
}

/** The acts that every open piece takes, none of which does anything. */
const OPEN = {
  restart: done,
  close: done,
  comment: done,
} satisfies Partial<Acts>;

/** What one takes besides that nobody paused and nobody holds. */
const FREE: Partial<Acts> = { ...OPEN, pause: done, takeOver: done };

/** Returns what answers the ask of a piece, where it has one. */
function answering({ asks }: Piece): Partial<Acts> {
  switch (asks?.kind) {
    case "question":
      return { answer: done };
    case "brief":
      return { accept: done, askForChanges: done };
    case undefined:
      return {};
  }
}

/** What a reader may do on each board: all that it offers. */
const MAY: May = {
  role: "member",
  holds: {
    answer: true,
    accept: true,
    askForChanges: true,
    pause: true,
    resume: true,
    takeOver: true,
    handBack: true,
    restart: true,
    close: true,
    reopen: true,
    comment: true,
  },
};

/** Returns the port of a piece that a person reads at an instant, with the acts that it takes as it stands, and what answers its ask. */
function port(reader: string, now: string, piece: Piece, acts: Partial<Acts> = FREE): PiecePort {
  return {
    organisation: "Quillmoor",
    reader,
    zone: "UTC",
    now,
    leads: EVERY_PLACE,
    search: () => Promise.resolve([]),
    piece,
    may: MAY,
    acts: { ...acts, ...answering(piece) },
  };
}

/** What follows a brief's opening, which the boards leave out under their press, more. */
const REST = ["The boards draw no more of this brief."];

const INSIGHTS = { name: "Insights", href: "#page-project/insights" };
const PLATFORM = { name: "Platform", href: "#page-project/platform" };
const STOREFRONT = { name: "Storefront", href: "#page-project/storefront" };
const POSTGRES = { name: "Move to Postgres 17", href: "#page-plan/PLT-7" };

/** What the agent asked of the refunds. */
const QUESTION = "Count the refunds by the day they settled, or by the day they were made?";

/** The refunds' piece, which is drawn as its agent asks and as it is answered. */
const REFUNDS = {
  key: "INS-12",
  title: "Why did Tuesday's refunds total drop?",
  within: [INSIGHTS],
  brief: {
    opens:
      "Find why Tuesday's refunds total in finance's report fell against Monday's, from the refunds table, and name the cause.",
    rest: REST,
  },
  owner: "Dara Quinn",
  engineer: "Tomás Reyes",
  traced: true,
  checks: [],
} as const;

/** The note that both of the refunds' boards draw. */
const COUNTING: Entry = {
  kind: "note",
  at: "2026-12-10T13:53:00Z",
  says: "Counting Monday's and Tuesday's refunds both ways",
};

/** The agent asks the reader something. The piece waits for that answer and for nothing else, so the page says no sentence beside it. */
export const question: PiecePort = port("Tomás Reyes", "2026-12-10T14:20:00Z", {
  ...REFUNDS,
  money: { spend: 6, limit: 30 },
  standing: { kind: "said", says: undefined },
  asks: {
    kind: "question",
    ask: "refunds-day",
    asked: "2026-12-10T14:05:00Z",
    question: QUESTION,
    options: [
      { option: "settled", says: "By the day they settled", recommended: true },
      { option: "made", says: "By the day they were made", recommended: false },
    ],
  },
  activity: [
    {
      kind: "note",
      at: "2026-12-10T13:52:00Z",
      says: "Reading how finance's report counts refunds",
    },
    COUNTING,
  ],
  earlier: false,
});

/** What the boards say of a piece that no agent has started. */
const UNSTARTED = "No agent has started it yet.";

/** How the piece of the accounts store began. */
const ASKED_FOR: Entry = { kind: "created", at: "2026-12-02T16:00:00Z", by: "Mira Okafor" };

/** No agent has started the piece. */
export const waiting: PiecePort = port("Tomás Reyes", "2026-12-10T14:20:00Z", {
  key: "PLT-30",
  title: "Fail the accounts store over and back",
  within: [PLATFORM, POSTGRES],
  brief: {
    opens:
      "Fail the accounts store over to its 17 replica and back again, at a quiet hour, by the steps in failover-accounts.md.",
    rest: REST,
  },
  owner: "Mira Okafor",
  engineer: "Tomás Reyes",
  money: { spend: 0, limit: 60 },
  standing: { kind: "waiting" },
  activity: [ASKED_FOR, { kind: "unstarted", says: UNSTARTED }],
  earlier: false,
  traced: false,
  checks: [],
});

/** No agent has started the piece, and the page says why. */
export const inLine: PiecePort = {
  ...waiting,
  piece: {
    ...waiting.piece,
    activity: [
      ASKED_FOR,
      {
        kind: "unstarted",
        says: "The piece is in line. An agent starts as soon as there is room for one.",
      },
    ],
  },
};

/** The brief waits for the reader to accept it, and the piece for that alone, so the page says no sentence beside it. */
export const brief: PiecePort = port("Priya Lund", "2026-12-10T14:20:00Z", {
  key: "STO-21",
  title: "A dark theme for the account pages",
  within: [STOREFRONT],
  brief: {
    opens:
      "Give the account pages a dark theme that follows the phone's or the browser's own setting, with a switch on the account page. The checkout keeps its light theme. Done when every account page passes the contrast check in both themes.",
    rest: [],
  },
  owner: "Dara Quinn",
  engineer: "Priya Lund",
  money: { spend: 0, limit: 30 },
  standing: { kind: "said", says: undefined },
  asks: {
    kind: "brief",
    ask: "dark-theme-brief",
    asked: "2026-12-10T09:05:00Z",
    why: "It is small, it touches the account pages alone, and the kit's tokens already carry a dark theme.",
  },
  activity: [
    { kind: "created", at: "2026-12-10T08:52:00Z", by: "Dara Quinn" },
    { kind: "unstarted", says: UNSTARTED },
  ],
  earlier: false,
  traced: false,
  checks: [],
});

/** The same brief, which hides three characters after its second sentence. */
export const hiding: PiecePort = {
  ...brief,
  piece: {
    ...brief.piece,
    brief: {
      opens: brief.piece.brief.opens.replace(" Done", " \u200B\u2060\u200B Done"),
      rest: [],
    },
  },
};

/** What the page holds once its reader has them shown. */
export const unhidden: Held = { ...AT_FIRST, hidden: true };

/** The billing store's piece, which is drawn as its agent works on it and as it is paused. */
const BILLING = {
  key: "PLT-28",
  title: "Move the billing store",
  within: [PLATFORM, POSTGRES],
  brief: {
    opens:
      "Move the billing service's writes from its Postgres 15 primary to billing-17, the 17 replica that already follows it.",
    rest: REST,
  },
  owner: "Mira Okafor",
  engineer: "Jun Hale",
  traced: true,
} as const;

/** Returns the checks of the billing store's piece, the second of which stands as given. */
function checked(second: string): Piece["checks"] {
  return [
    { check: "the billing tests on 17", stands: "passed" },
    { check: "billing read-only under a minute", stands: second },
    {
      check: "billing answers on 17 with its replication lag under a minute at peak",
      stands: "pending",
    },
  ];
}

/** What happened to it, on the two boards that draw its agent at work. */
const WORKED: readonly Entry[] = [
  {
    kind: "note",
    at: "2026-12-10T13:51:00Z",
    says: "Copying the last invoice number exactly",
  },
  {
    kind: "note",
    at: "2026-12-10T13:54:00Z",
    says: "Checking the migration's locks against billing-17",
  },
  {
    kind: "comment",
    at: "2026-12-10T13:59:00Z",
    by: { kind: "person", name: "Tomás Reyes" },
    says: "Keep 15's last invoice number in the pull request's note, so the undo can set it back.",
    reached: "2026-12-10T13:59:00Z",
  },
  {
    kind: "note",
    at: "2026-12-10T13:59:00Z",
    says: "Ending any write that would hold the switch",
  },
];

/** Its agent is at work. */
export const atWork: PiecePort = port("Tomás Reyes", "2026-12-10T14:20:00Z", {
  ...BILLING,
  money: { spend: 54, limit: 120 },
  standing: {
    kind: "working",
    turn: {
      stands: "running",
      began: "2026-12-10T13:51:00Z",
      heard: "2026-12-10T14:19:30Z",
      asOf: "2026-12-10T14:20:00Z",
      does: { says: "Rehearsing the lock plan on staging", since: "2026-12-10T14:02:00Z" },
    },
    checklist: { done: 4, all: 7 },
  },
  activity: [
    {
      kind: "answered",
      at: "2026-12-10T13:51:00Z",
      by: { kind: "person", name: "Jun Hale" },
      says: "They must run on with no gap. Copy the last number exactly, while billing is read-only.",
      reached: "2026-12-10T13:51:00Z",
    },
    ...WORKED,
  ],
  earlier: true,
  checks: checked("running"),
});

/** Its agent is at work, and the reader's role holds none of the acts that the page offers. */
export const actsOff: PiecePort = { ...atWork, may: { role: "member", holds: {} } };

/** The reader has just sent its agent a comment. */
export const commentSent: PiecePort = {
  ...atWork,
  piece: {
    ...atWork.piece,
    activity: [
      ...WORKED,
      {
        kind: "comment",
        at: "2026-12-10T14:20:00Z",
        by: { kind: "person", name: "Tomás Reyes" },
        says: "Rehearse it at the peak hour's write rate, not the day's average.",
        reached: false,
      },
    ],
  },
};

/** The reader paused it. */
export const paused: PiecePort = port(
  "Jun Hale",
  "2026-12-11T14:20:00Z",
  {
    ...BILLING,
    money: { spend: 110, limit: 120 },
    standing: {
      kind: "paused",
      by: { name: "Jun Hale", you: true },
      at: "2026-12-11T11:34:00Z",
    },
    activity: [
      { kind: "note", at: "2026-12-10T16:10:00Z", says: "Running the migration on the replica" },
      {
        kind: "note",
        at: "2026-12-11T08:40:00Z",
        says: "Running the migration on the replica again",
      },
      {
        kind: "note",
        at: "2026-12-11T10:45:00Z",
        says: "Switching billing's reads to the replica",
      },
      { kind: "paused", at: "2026-12-11T11:34:00Z", by: "Jun Hale" },
    ],
    earlier: true,
    checks: checked("pending"),
  },
  { ...OPEN, resume: done, takeOver: done },
);

/** The reader took it over. */
export const takenOver: PiecePort = port(
  "Tomás Reyes",
  "2026-12-10T14:20:00Z",
  {
    key: "PLT-32",
    title: "Alert when the lag passes a minute",
    within: [PLATFORM, POSTGRES],
    brief: {
      opens:
        "Alert the on-call engineer when the replication lag passes a minute for five minutes running.",
      rest: REST,
    },
    owner: "Mira Okafor",
    engineer: "Tomás Reyes",
    money: { spend: 14, limit: 60 },
    standing: { kind: "taken-over" },
    activity: [
      {
        kind: "note",
        at: "2026-12-10T10:23:00Z",
        says: "Writing the alert for a lag past a minute",
      },
      {
        kind: "note",
        at: "2026-12-10T10:31:00Z",
        says: "Testing the alert against an hour of recorded lag",
      },
      { kind: "note", at: "2026-12-10T10:41:00Z", says: "Choosing whom the alert pages" },
      { kind: "taken-over", at: "2026-12-10T11:05:00Z", by: "Tomás Reyes" },
      { kind: "saved", branch: "saved/PLT-32" },
    ],
    earlier: true,
    traced: true,
    checks: [],
  },
  { ...OPEN, pause: done, handBack: done },
);

/** A tag keeps agents off it. */
export const held: PiecePort = port(
  "Priya Lund",
  "2026-12-10T14:20:00Z",
  {
    key: "STO-19",
    title: "Import the old orders",
    within: [STOREFRONT],
    brief: {
      opens:
        "Import the orders of the old shop from its export, orders-2019-2024.csv, into the store's orders table, each with its buyer and its lines.",
      rest: REST,
    },
    owner: "Priya Lund",
    engineer: "Priya Lund",
    money: { spend: 19, limit: 60 },
    standing: {
      kind: "held",
      tag: "legal",
      by: { name: "Mira Okafor", you: false },
      at: "2026-12-10T14:02:00Z",
    },
    activity: [
      {
        kind: "note",
        at: "2026-12-10T09:08:00Z",
        says: "Writing the import into the store's orders table",
      },
      { kind: "note", at: "2026-12-10T09:30:00Z", says: "Comparing the totals by month" },
      {
        kind: "note",
        at: "2026-12-10T09:43:00Z",
        says: "Finding the three months whose totals differ",
      },
    ],
    earlier: true,
    traced: true,
    checks: [],
  },
  { ...OPEN, takeOver: done },
);

/** It closed with an answer. */
export const answered: PiecePort = port(
  "Tomás Reyes",
  "2026-12-10T15:20:00Z",
  {
    ...REFUNDS,
    money: { spend: 8, limit: 30 },
    standing: {
      kind: "answered",
      at: "2026-12-10T15:12:00Z",
      answer:
        "Tuesday's refunds total dropped because two refunds made on Tuesday settled on Wednesday: counted by the day they settled, Tuesday is $1,180 and Wednesday $1,640, both inside their usual band.",
      evidence: [
        "queries/refunds_by_settled_day.sql",
        "the billing store's refunds table, read at 15:04",
        "finance's sheet for December, rows 214 to 231",
      ],
    },
    activity: [
      COUNTING,
      {
        kind: "asked",
        at: "2026-12-10T14:05:00Z",
        by: { kind: "agent" },
        to: "Tomás Reyes",
        says: QUESTION,
      },
      {
        kind: "answered",
        at: "2026-12-10T15:03:00Z",
        by: { kind: "person", name: "Tomás Reyes" },
        says: "By the day they settled",
        reached: "2026-12-10T15:03:00Z",
      },
      {
        kind: "note",
        at: "2026-12-10T15:03:00Z",
        says: "Counting Tuesday by the day its refunds settled",
      },
      {
        kind: "note",
        at: "2026-12-10T15:05:00Z",
        says: "Matching the two late refunds against finance's sheet",
      },
      {
        kind: "note",
        at: "2026-12-10T15:11:00Z",
        says: "Writing the cause into the report's notes",
      },
    ],
    earlier: true,
  },
  { reopen: done, comment: done },
);
