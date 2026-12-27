// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The invented data that the boards of the
// canvas `additions` draw (DS-BOARD-005): one project, Orchard, its plans, its pieces and their
// engineers, none a real one's. Each piece is held once, with its plan and its role, and every board
// draws Orchard's columns and counts from that one list (`OPEN`), so that no two boards tell it
// differently. Durations are in DS-TYPE-005's form, instants in the organisation's zone, said once
// in each frame.
import { needsPerson, type Piece } from "./parts.ts";
import { seconds, type StationDrawn } from "./parts-record.ts";
import { type Role, type Station, STATIONS } from "./marks.ts";

/**
 * The plans of the project, the pieces of no plan last, each with how much of it closed, held once:
 * how many of its pieces are done and how many were dropped, and how many of its landings were
 * reverted (each a landing's line and a revert's in its record). Its progress to its next milestone,
 * the board's quiet line and the records' "and N more" are worked out from these. Then what it has
 * spent, and how long a revision of it has waited for acceptance, which puts it at the station plan
 * ("" where none waits: its accepted revision is worked).
 */
export const PLANS = {
  signIn: {
    name: "Faster sign-in",
    milestone: { name: "beta", after: 30 },
    done: 11,
    dropped: 1,
    reverted: 0,
    spent: 240,
    atPlan: "40 min",
  },
  billing: {
    name: "Billing export",
    milestone: { name: "first export", after: 9 },
    done: 4,
    dropped: 0,
    reverted: 1,
    spent: 96,
    atPlan: "",
  },
  none: {
    name: "Outside any plan",
    milestone: undefined,
    done: 3,
    dropped: 1,
    reverted: 0,
    spent: 76,
    atPlan: "",
  },
} as const;

/** The people of Orchard and Quarry, by their initials, each an invented name, as the first release's screens name a person in words ("Jo Tan's sign-off"). */
export const PEOPLE = {
  AM: "Ana Moss",
  JT: "Jo Tan",
  RK: "Rui Kato",
  MO: "Mo Odin",
  DV: "Dee Vale",
} as const;

/** Returns a plan's progress to its next milestone, worked out from how many of its pieces are done: "11 of 30 · beta"; none outside any plan. */
export function progressOf(plan: PlanKey): string {
  const { done, milestone } = PLANS[plan];
  return milestone === undefined ? "" : `${done} of ${milestone.after} · ${milestone.name}`;
}

/** Returns how far a plan is to its next milestone, of 100, for its meter. */
export function progressMeter(plan: PlanKey): number {
  const { done, milestone } = PLANS[plan];
  return milestone === undefined ? 0 : Math.round((100 * done) / milestone.after);
}

/** A plan of Orchard, or the pieces outside any plan. */
export type PlanKey = keyof typeof PLANS;

/** A piece of Orchard: the piece, the plan whose lane and group it stands in, and its id in that plan where a revision names it. */
export type Held = Piece & { readonly plan: PlanKey; readonly id?: string };

/** The pieces, by what each shows, a plan's pieces together. */
export const PIECES = {
  question: {
    key: "OR-138",
    title: "Rate-limit the reset link",
    role: "needs a person",
    wait: "a person's answer: waits on AM",
    clock: "2 h 10 min",
    who: { person: "AM", agent: "investigate" },
    plan: "signIn",
  },
  amberWins: {
    key: "OR-152",
    title: "Sign-in by passkey",
    role: "working",
    live: "build · writing the tests",
    alsoPerson: "a person's answer: waits on AM",
    clock: "31 min",
    checklist: [3, 6],
    who: { person: "AM", agent: "build" },
    plan: "signIn",
  },
  atWork: {
    key: "OR-142",
    title: "Move sessions to the new table",
    role: "working",
    // an agent's note has no length: this one is long enough that a tile cuts it at two lines, as the kit declares
    live: "build · running the migration against a copy of the sessions table, then timing the cutover night",
    clock: "4 min",
    checklist: [3, 7],
    who: { person: "AM", agent: "build" },
    plan: "signIn",
    id: "new-table",
  },
  justStarted: {
    key: "OR-161",
    title: "Read and write both tables",
    role: "working",
    live: "build · planning its checklist",
    clock: "48 s",
    checklist: [0, 4],
    who: { person: "JT", agent: "build" },
    plan: "signIn",
    id: "dual-write",
  },
  out: {
    key: "OR-139",
    title: "Split the web bundle",
    role: "working",
    out: "line 142, read 09:41:07",
    clock: "9 min",
    checklist: [4, 8],
    who: { person: "JT", agent: "build" },
    plan: "signIn",
  },
  check: {
    key: "OR-133",
    title: "Retire the old token cookie",
    role: "landing",
    wait: "a check",
    live: "build · rerunning the checks",
    clock: "1 h 12 min",
    checklist: [7, 7],
    who: { person: "RK", agent: "build" },
    plan: "signIn",
  },
  signOff: {
    key: "OR-129",
    title: "Export the month's invoices",
    role: "awaiting sign-off",
    clock: "1 h 02 min",
    checklist: [6, 6],
    who: { person: "JT", agent: "build" },
    plan: "billing",
  },
  yes: {
    key: "OR-155",
    title: "Put the plan's milestone in the export",
    role: "waiting for a yes",
    clock: "40 min",
    who: { person: "JT", agent: "plan" },
    plan: "billing",
  },
  slot: {
    key: "OR-151",
    title: "Show the expiry on the sign-in page",
    role: "working",
    wait: "a slot",
    clock: "12 min",
    checklist: [2, 5],
    who: { person: "JT", agent: "build" },
    plan: "billing",
  },
  paused: {
    key: "OR-149",
    title: "Cache the price list",
    role: "working",
    tag: "paused",
    clock: "6 min, stopped",
    checklist: [2, 6],
    who: { person: "RK", agent: "build" },
    plan: "billing",
  },
  money: {
    key: "OR-146",
    title: "Stream the export in pages",
    role: "working",
    wait: "the piece's money",
    clock: "50 min",
    checklist: [3, 5],
    who: { person: "RK", agent: "build" },
    plan: "billing",
  },
  done: {
    key: "OR-121",
    title: "Tidy the billing schema",
    role: "done",
    checklist: [5, 5],
    who: { person: "AM", agent: "build" },
    plan: "billing",
  },
  sessionIndex: {
    key: "OR-124",
    title: "Index the sessions table",
    role: "done",
    checklist: [4, 4],
    who: { person: "AM", agent: "build" },
    plan: "signIn",
    id: "session-index",
  },
  answer: {
    key: "OR-126",
    title: "Find why reset mails arrive late",
    role: "done",
    who: { person: "RK", agent: "investigate" },
    plan: "none",
  },
  rememberMe: {
    key: "OR-118",
    title: "A remember-me box",
    role: "dropped",
    who: { person: "MO" },
    plan: "signIn",
    id: "remember-me",
  },
  intake: {
    key: "OR-160",
    title: "Spike: a faster test runner",
    role: "intake",
    clock: "2 d",
    who: { person: "RK" },
    plan: "none",
  },
  toStart: {
    key: "OR-147",
    title: "Index the audit log",
    role: "waiting to start",
    wait: "a slot",
    clock: "25 min",
    who: { person: "AM", agent: "build" },
    plan: "none",
  },
  person: {
    key: "OR-158",
    title: "Write the incident note",
    role: "working",
    clock: "1 h 40 min",
    who: { person: "RK" },
    plan: "none",
  },
  quarantined: {
    key: "OR-144",
    title: "Upgrade the queue client",
    role: "working",
    tag: "quarantined",
    wait: "its turns fail",
    clock: "1 h 05 min",
    checklist: [1, 4],
    who: { person: "AM", agent: "build" },
    plan: "none",
  },
  failedCheck: {
    key: "OR-135",
    title: "Rotate the signing key",
    role: "landing",
    alsoPerson: "a check failed: waits on RK",
    clock: "22 min",
    checklist: [5, 5],
    who: { person: "RK", agent: "build" },
    plan: "none",
  },
  dropped: {
    key: "OR-117",
    title: "Old mail templates",
    role: "dropped",
    who: { person: "RK" },
    plan: "none",
  },
} as const satisfies Record<string, Held>;

/** Whether a piece is closed: done or dropped, the roles that are never a board's columns. */
function closed(role: Role): boolean {
  return role === "done" || role === "dropped";
}

/** Orchard's open pieces, each once, in the order the boards draw them: a closed piece is done or dropped. */
export const OPEN: readonly Held[] = Object.values(PIECES).filter((piece) => !closed(piece.role));

/** The pieces whose decisions a revision of Faster sign-in rests on or reverses, each with the decision's words (board 15). */
export const DECIDED = {
  keepColumn: {
    key: "OR-140",
    decision: "OR-140/2",
    words: "keep the old column until the reports move",
  },
  oneTable: {
    key: "OR-131",
    decision: "OR-131/1",
    words: "one table for both, cut over in one night",
  },
} as const;

/** Returns Orchard's open pieces, of one plan and of one role where they are given. */
export function piecesOf(plan?: PlanKey, role?: Role): Held[] {
  return OPEN.filter(
    (piece) =>
      (plan === undefined || piece.plan === plan) && (role === undefined || piece.role === role),
  );
}

/**
 * The organisation's other project, Quarry, whose pieces no board draws one by one: each its role,
 * its clock and its station, and whether it waits on a person. The stations count it with Orchard's.
 */
export const QUARRY = {
  name: "Quarry",
  spent: 188,
  pieces: [
    { role: "landing", clock: "3 d", station: "verify", person: false },
    { role: "landing", clock: "1 d", station: "judge", person: false },
    { role: "landing", clock: "1 h 12 min", station: "land", person: true },
    { role: "landing", clock: "18 min", station: "land", person: false },
    { role: "waiting to start", clock: "20 min", station: "queue", person: false },
    { role: "waiting to start", clock: "8 min", station: "queue", person: false },
    { role: "working", clock: "35 min", station: "build", person: false },
    { role: "working", clock: "12 min", station: "build", person: false },
    { role: "intake", clock: "5 h", station: "intake", person: false },
  ],
} as const satisfies {
  name: string;
  spent: number;
  pieces: readonly { role: Role; clock: string; station: Station; person: boolean }[];
};

/**
 * The plans at the station plan, as Overview counts it: those whose revision waits for acceptance
 * or is being planned, each since its hand-in; a plan whose accepted revision is worked is at none.
 */
const AT_PLAN: readonly { readonly clock: string }[] = Object.values(PLANS)
  .filter(({ atPlan }) => atPlan !== "")
  .map(({ atPlan }) => ({ clock: atPlan }));

/**
 * Returns the station of one of Orchard's open pieces, by the first of these that
 * holds: a turn that runs is at its kind's station; working or needing a person, at the station of
 * the kind that acted last; then intake, queue, and verify for sign-off or a check, else land.
 */
export function stationOf(piece: Piece): Station {
  if (piece.live !== undefined || piece.role === "working" || piece.role === "needs a person") {
    return piece.who.agent === "investigate" ? "investigate" : "build";
  }
  if (piece.role === "intake" || piece.role === "waiting for a yes") {
    return "intake";
  }
  if (piece.role === "waiting to start") {
    return "queue";
  }
  const check = (piece.wait ?? piece.alsoPerson ?? "").startsWith("a check");
  return piece.role === "awaiting sign-off" || check ? "verify" : "land";
}

/** Returns the clock that has run longest of those given, its duration alone. */
function longest(clocks: readonly string[]): string {
  const [first] = clocks.toSorted((one, other) => seconds(other) - seconds(one));
  return (first ?? "").split(",")[0] ?? "";
}

/** Each station's usual wait: a station whose oldest piece has waited longer says how far past it is. */
const USUAL: Readonly<Record<Station, string>> = {
  plan: "1 h",
  intake: "1 d",
  queue: "30 min",
  investigate: "3 h",
  build: "2 h",
  verify: "1 d",
  land: "2 h",
  deploy: "30 min",
  judge: "1 d",
};

/** Returns the organisation's stations, in their order: the plans at plan, and Orchard's and Quarry's pieces each at its station. */
export function stationsOf(): StationDrawn[] {
  const at: { station: Station; clock: string; person: boolean }[] = [
    ...AT_PLAN.map(({ clock }) => ({ station: "plan" as Station, clock, person: false })),
    ...OPEN.map((piece) => ({
      station: stationOf(piece),
      clock: piece.clock ?? "",
      person: needsPerson(piece),
    })),
    ...QUARRY.pieces.map(({ station, clock, person }) => ({ station, clock, person })),
  ];
  return STATIONS.map((station) =>
    stationHolding(
      station,
      at.filter((one) => one.station === station),
    ),
  );
}

/** Returns a station as it is drawn, from the pieces at it: their count, the oldest, and the people they wait on. */
function stationHolding(
  station: Station,
  here: readonly { clock: string; person: boolean }[],
): StationDrawn {
  const people = here.filter((one) => one.person).length;
  const oldest = longest(here.map(({ clock }) => clock));
  const past = seconds(oldest) > seconds(USUAL[station]) ? { past: USUAL[station] } : {};
  return people === 0
    ? { station, count: here.length, oldest, ...past }
    : { station, count: here.length, oldest, person: people, ...past };
}
