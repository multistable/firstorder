// SPDX-License-Identifier: Apache-2.0
// The adapter of Overview: its port, by the calls of the TypeScript client. It reads what waits for the
// reader, sends what they do about it, and says for each project how many open pieces stand where, by the
// server's own counts. What the server does not answer yet the caller gives, as `lacking.ts` names it, and
// the app has none to give: so nothing in the app draws the page by it, and no link leads there.
import type { KnownRole } from "firstorder/contracts/cards-page";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { type Reading, type Send, unanswered } from "../../../shell/calls.ts";
import type { OverviewPort, Project, Stands } from "../port.ts";
import { actsOf, askedOf } from "./asks.ts";
import type { Lacking } from "./lacking.ts";
import { type Columns, type DayRead, readDay } from "./read.ts";

/** Whose work is read, and when. */
export interface At {
  readonly org: string;
  readonly now: string;
}

/** How many open pieces of a project stand in each of its columns. */
type Counts = Omit<Project, "project" | "name" | "href">;

/** The roles that each column of a project holds (DS-LIST-001). A card in any other, as one that a newer server knows, is in no count. */
const ROLES: Readonly<Record<keyof Counts, readonly KnownRole[]>> = {
  waiting: ["intake", "waiting_to_start"],
  working: ["working"],
  person: ["waiting_for_yes", "needs_person", "awaiting_signoff"],
  landing: ["landing"],
};

/** Returns how many cards the server counts in all, in whatever role. */
function sumOf(columns: Columns): number {
  return columns.reduce((sum, { cards }) => sum + cards, 0);
}

/** Returns how many of a project's open cards stand in each column. */
function countsOf(columns: Columns): Counts {
  const among = (roles: readonly KnownRole[]): number =>
    sumOf(columns.filter(({ role }) => roles.some((known) => known === role)));
  return {
    waiting: among(ROLES.waiting),
    working: among(ROLES.working),
    person: among(ROLES.person),
    landing: among(ROLES.landing),
  };
}

/**
 * Returns each of the reader's projects that has an open card, with its counts; or nothing where the
 * projects together do not count what the server counts over every board, since a card is then on a board
 * that is none of them, and no name is known to say that project by. A card that was opened or closed
 * between the calls reads so too, until the day is read again.
 */
function projectsOf(
  { columns, ofBoards }: DayRead,
  projects: Lacking["projects"],
): readonly Project[] | undefined {
  if (sumOf(ofBoards.flat()) !== sumOf(columns)) {
    return undefined;
  }
  return projects.flatMap((project, at) => {
    const own = ofBoards[at] ?? [];
    return sumOf(own) === 0 ? [] : [{ ...project, ...countsOf(own) }];
  });
}

/**
 * Returns how the page stands, or nothing where no signed board draws how it does, as where one ask is such
 * that none draws it: it is not left out in silence. A day with no open card is the first one only where no
 * repository is connected, no piece was ever at work and no ask waits; no board draws any other such day.
 */
function standsOf(
  read: DayRead,
  { projects, connected, connect, everAtWork, pieceAt }: Lacking,
): Stands | undefined {
  const asks = read.waiting.map((one) => askedOf(one, pieceAt));
  if (!asks.every((asked) => asked !== undefined)) {
    return undefined;
  }
  if (sumOf(read.columns) === 0) {
    const [first] = projects;
    const begun = connected || everAtWork || asks.length > 0;
    return begun || first === undefined
      ? undefined
      : { kind: "first-day", project: first.name, connect };
  }
  const counted = projectsOf(read, projects);
  return counted === undefined ? undefined : { kind: "today", asks, projects: counted };
}

/** Reads what waits for the reader and the open work of an organisation, and gives Overview's port, whose acts `send` sends: the page's one sender, the same for each reading. */
export async function overviewOf(
  credentials: Credentials,
  { org, now }: At,
  send: Send,
  lacking: Lacking,
): Promise<Reading<OverviewPort>> {
  let read: DayRead | RefusalDrawn;
  try {
    const boards = lacking.projects.map(({ project }) => project);
    read = await readDay(credentials, org, boards);
  } catch (error) {
    return { kind: "refused", refused: unanswered(error) };
  }
  if (!("waiting" in read)) {
    return { kind: "refused", refused: read };
  }
  const stands = standsOf(read, lacking);
  if (stands === undefined) {
    return { kind: "undrawn" };
  }
  const { organisation, reader, zone, search, paused } = lacking;
  const port: OverviewPort = {
    organisation,
    reader,
    zone,
    now,
    search,
    ...(paused === undefined ? {} : { inForce: paused }),
    stands,
    acts: actsOf(credentials, org, read, send, lacking),
  };
  return { kind: "drawn", port };
}
