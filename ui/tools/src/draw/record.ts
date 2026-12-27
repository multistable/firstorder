// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Orchard's record of what closed, the
// invented data that the boards draw it from (DS-BOARD-005): each pull request, each close and
// each revert once, with its time, its person and its pull requests, and the counts worked out
// from it. Orchard's plans and pieces are `content.ts`'s.
import { type Held, PIECES, PLANS, type PlanKey } from "./content.ts";
import { type Close, type Step } from "./parts-record.ts";

/** A pull request of a piece: its repository, its number, and what the forge saw of it, step by step. */
export interface Pull {
  readonly repository: string;
  readonly number: string;
  readonly steps: readonly Step[];
}

/** The pull requests of Orchard's closes, each once. */
export const PULLS = {
  sessionIndex: {
    repository: "orchard-api",
    number: "#405",
    steps: [
      { kind: "opened", at: "22 Dec 13:02", by: "the build agent, for AM" },
      { kind: "checks green", at: "22 Dec 13:40" },
      { kind: "merged", at: "22 Dec 15:10" },
    ],
  },
  schemaApi: {
    repository: "orchard-api",
    number: "#398",
    steps: [
      { kind: "opened", at: "20 Dec 11:15", by: "the build agent, for AM" },
      { kind: "checks green", at: "20 Dec 12:02" },
      { kind: "merged", at: "20 Dec 14:24" },
    ],
  },
  schemaWeb: {
    repository: "orchard-web",
    number: "#93",
    steps: [
      { kind: "opened", at: "20 Dec 11:40", by: "the build agent, for AM" },
      { kind: "checks green", at: "20 Dec 12:20" },
      { kind: "merged", at: "20 Dec 14:30" },
    ],
  },
  invoices: {
    repository: "orchard-web",
    number: "#95",
    steps: [
      { kind: "merged", at: "18 Dec 16:40" },
      { kind: "deployed", at: "18 Dec 16:52" },
      { kind: "reverted", word: "reverted in #96", at: "18 Dec 17:20", by: "RK" },
    ],
  },
  invoicesRevert: {
    repository: "orchard-web",
    number: "#96",
    steps: [
      { kind: "opened", at: "18 Dec 17:05", by: "RK" },
      { kind: "checks green", at: "18 Dec 17:16" },
      { kind: "merged", at: "18 Dec 17:20" },
    ],
  },
} as const satisfies Record<string, Pull>;

/**
 * One close of a piece, or a revert, which reopens it (DS-TRACK-005): how, when, who where a person
 * did, the pull requests whose merge it is; for a revert, the landing it reverts and that landing's
 * pull requests; on the piece's own page, the change it closed; on its plan's page, what it taught.
 */
export interface Closed {
  readonly piece?: Held;
  readonly close: Close;
  readonly when: string;
  readonly by?: string;
  readonly pulls: readonly Pull[];
  readonly reverts?: { readonly landing: string; readonly pulls: readonly Pull[] };
  readonly change?: string;
  readonly taught?: string;
}

/** Orchard's record of what closed, newest first: each close of its pieces held once, and each revert, a line of its own. */
export const RECORD: readonly Closed[] = [
  { piece: PIECES.dropped, close: "dropped", when: "23 Dec 11:20", by: "RK", pulls: [] },
  {
    piece: PIECES.sessionIndex,
    close: "landed",
    when: "22 Dec 15:10",
    pulls: [PULLS.sessionIndex],
    taught: "An index on the user's id halves a sign-in's reads; the new table wants the same.",
  },
  { piece: PIECES.answer, close: "answered", when: "21 Dec 16:30", pulls: [] },
  { piece: PIECES.rememberMe, close: "dropped", when: "21 Dec 10:05", by: "MO", pulls: [] },
  {
    piece: PIECES.done,
    close: "landed",
    when: "20 Dec 14:30",
    pulls: [PULLS.schemaApi, PULLS.schemaWeb],
  },
  {
    piece: PIECES.signOff,
    close: "reverted",
    when: "18 Dec 17:20",
    by: "RK",
    pulls: [PULLS.invoicesRevert],
    reverts: { landing: "18 Dec 16:40", pulls: [PULLS.invoices] },
    change: "revision 2's change",
  },
  {
    piece: PIECES.signOff,
    close: "landed",
    when: "18 Dec 16:40",
    pulls: [PULLS.invoices],
    change: "revision 2's change",
  },
];

/** Returns how many of Orchard's pieces are done and how many were dropped, over its plans and outside them, for the one quiet line that opens its board. */
export function closedCounts(): { readonly done: number; readonly dropped: number } {
  const plans = Object.values(PLANS);
  return {
    done: plans.reduce((sum, { done }) => sum + done, 0),
    dropped: plans.reduce((sum, { dropped }) => sum + dropped, 0),
  };
}

/**
 * Returns how many lines the record of what closed holds, of a plan or of the whole project: a line
 * for each piece done or dropped, and two for each landing reverted, the landing's and the revert's.
 */
export function recordLength(plan?: PlanKey): number {
  const plans = plan === undefined ? Object.values(PLANS) : [PLANS[plan]];
  return plans.reduce((sum, { done, dropped, reverted }) => sum + done + dropped + 2 * reverted, 0);
}
