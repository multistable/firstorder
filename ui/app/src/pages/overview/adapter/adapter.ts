// SPDX-License-Identifier: Apache-2.0
// The adapter of Overview: its port, by the calls of the TypeScript client. It reads the open cards, and
// counts for each project how many stand where. What the server does not answer yet the caller gives, as
// `lacking.ts` names it, and the app has none to give: so nothing in the app draws the page by it, and no
// link leads there.
import type { ListedCard } from "firstorder/contracts/cards-page";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { type Reading, unanswered } from "../../../shell/calls.ts";
import type { OverviewPort, Project, Stands } from "../port.ts";
import type { Lacking } from "./lacking.ts";
import { openCards } from "./read.ts";

/** Whose work is read, and when. */
export interface At {
  readonly org: string;
  readonly now: string;
}

/** How many open pieces of a project stand in each of its columns. */
type Counts = Omit<Project, "project" | "name" | "href">;

/** The roles that each column of a project holds (DS-LIST-001). A card in any other, as one that a newer server knows, is in no count. */
const ROLES: Readonly<Record<keyof Counts, readonly string[]>> = {
  waiting: ["intake", "waiting_to_start"],
  working: ["working"],
  person: ["waiting_for_yes", "needs_person", "awaiting_signoff"],
  landing: ["landing"],
};

/** Returns how many of a project's open cards stand in each column. */
function countsOf(cards: readonly ListedCard[]): Counts {
  const among = (roles: readonly string[]): number =>
    cards.filter(({ role }) => roles.includes(role)).length;
  return {
    waiting: among(ROLES.waiting),
    working: among(ROLES.working),
    person: among(ROLES.person),
    landing: among(ROLES.landing),
  };
}

/**
 * Returns each of the reader's projects that has an open card, with its counts; or nothing where a card is
 * on a board that is none of those projects, since no name is known to say that project by.
 */
function projectsOf(
  cards: readonly ListedCard[],
  projects: Lacking["projects"],
): readonly Project[] | undefined {
  if (cards.some(({ board }) => projects.every(({ project }) => project !== board))) {
    return undefined;
  }
  return projects.flatMap((project) => {
    const own = cards.filter(({ board }) => board === project.project);
    return own.length === 0 ? [] : [{ ...project, ...countsOf(own) }];
  });
}

/**
 * Returns how the page stands, or nothing where no signed board draws how it does. A day with no open card
 * is the first one only where no repository is connected, no piece was ever at work and no ask waits; no
 * board draws any other such day.
 */
function standsOf(
  cards: readonly ListedCard[],
  { asks, projects, connected, connect, everAtWork }: Lacking,
): Stands | undefined {
  if (cards.length === 0) {
    const [first] = projects;
    const begun = connected || everAtWork || asks.length > 0;
    return begun || first === undefined
      ? undefined
      : { kind: "first-day", project: first.name, connect };
  }
  const counted = projectsOf(cards, projects);
  return counted === undefined ? undefined : { kind: "today", asks, projects: counted };
}

/** Reads the open work of an organisation, and gives Overview's port. */
export async function overviewOf(
  credentials: Credentials,
  { org, now }: At,
  lacking: Lacking,
): Promise<Reading<OverviewPort>> {
  let cards: ListedCard[] | RefusalDrawn;
  try {
    cards = await openCards(credentials, org);
  } catch (error) {
    return { kind: "refused", refused: unanswered(error) };
  }
  if (!Array.isArray(cards)) {
    return { kind: "refused", refused: cards };
  }
  const stands = standsOf(cards, lacking);
  if (stands === undefined) {
    return { kind: "undrawn" };
  }
  const { organisation, reader, zone, search, paused, answers, raise, passOn } = lacking;
  const port: OverviewPort = {
    organisation,
    reader,
    zone,
    now,
    search,
    ...(paused === undefined ? {} : { inForce: paused }),
    stands,
    acts: { ...answers, raise, passOn },
  };
  return { kind: "drawn", port };
}
