// SPDX-License-Identifier: Apache-2.0
// The adapter of Overview: what keeps the page right, by the calls of the TypeScript client. It reads who
// reads the page and what waits for them, sends what they do about it, and says for each project how many open
// pieces stand where, by the server's own counts. What the server does not answer or do yet is absent from
// the port, and the page draws nothing in its place.
import type { CallerView } from "firstorder/contracts/caller";
import type { KnownRole } from "firstorder/contracts/cards-page";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import type { Calls, Kept } from "../../../shell/again.ts";
import { asksWhetherNew, type Send, unanswered } from "../../../shell/calls.ts";
import type { OverviewPort, Project, Stands } from "../port.ts";
import { actsOf, askedOf, Rows } from "./asks.ts";
import { type BoardRead, type Columns, isAnyOpen } from "./boards.ts";
import { type DayRead, isRefused, readCaller, readDay, readPlace } from "./read.ts";

/** The facts of the page: its port, but for what it has of its being read again. */
export type Facts = Omit<OverviewPort, keyof Kept>;

/** How many open pieces of a project stand in each of its columns. */
type Counts = Omit<Project, "project" | "name" | "href">;

/** The roles that each column of a project holds (DS-LIST-001). A card in any other, as one that a newer server knows, is in no count. */
const ROLES: Readonly<Record<keyof Counts, readonly KnownRole[]>> = {
  waiting: ["intake", "waiting_to_start"],
  working: ["working"],
  person: ["waiting_for_yes", "needs_person", "awaiting_signoff"],
  landing: ["landing"],
};

/** Returns how many cards the server counts in some of the roles. */
function among(columns: Columns, roles: readonly string[]): number {
  return columns.reduce((sum, { role, cards }) => (roles.includes(role) ? sum + cards : sum), 0);
}

/** Returns the project that a board is, where a card of it is open, in whatever role: none else has a row. The page of a project is not built, so it has no address. */
function projectOf({ id, name, columns }: BoardRead): readonly Project[] {
  return isAnyOpen(columns)
    ? [
        {
          project: id,
          name,
          waiting: among(columns, ROLES.waiting),
          working: among(columns, ROLES.working),
          person: among(columns, ROLES.person),
          landing: among(columns, ROLES.landing),
        },
      ]
    : [];
}

/**
 * Returns how the page stands. It is the first day until a card was there that the reader may read, and it is
 * not said to be where nothing can tell. Whether a repository is connected is told to an administrator alone,
 * and the page where one is connected is not built, so the first day says nothing of it to anybody. Something
 * that waits and has no words for the reader has no row, and the day says that it is so.
 */
function standsOf({ waiting, boards, isNew }: DayRead): Stands {
  if (isNew) {
    return { kind: "first-day" };
  }
  const asks = waiting.flatMap((one) => askedOf(one) ?? []);
  return {
    kind: "today",
    asks,
    ...(asks.length === waiting.length ? {} : { unsaid: true }),
    projects: boards.flatMap((board) => projectOf(board)),
  };
}

/** Returns what the bar says of whoever reads the page: the organisation by its name, or else by its id, and the person by theirs, or else by their address. */
function frameOf({
  organisation: { id, name = id, zone },
  address,
  actor,
  name: reader = address ?? actor,
}: CallerView): Pick<Facts, "organisation" | "reader" | "zone"> {
  return { organisation: name, reader, zone };
}

/** Returns the facts of the page while nothing of the day is read. */
function unread(
  frame: Pick<Facts, "organisation" | "reader" | "zone">,
  acts: Facts["acts"],
): Facts {
  return { ...frame, stands: { kind: "reading" }, acts };
}

/** Returns what a call gives, or its refusal where nothing answered it. */
async function answered<Given>(call: Promise<Given>): Promise<Given | RefusalDrawn> {
  try {
    return await call;
  } catch (error) {
    return unanswered(error);
  }
}

/** Returns what sends a page's acts, and tells the page's rows of the revision that each leaves its card at. */
function telling(send: Send, { wrote }: Rows): Send {
  return (command, to, sent, call) =>
    send(command, to, sent, async (at, held) => {
      const answer = await call(at, held);
      if (answer.ok) {
        wrote(to.card, answer.result.revision);
      }
      return answer;
    });
}

/**
 * Returns the facts of the page while nothing at all is read, and the calls that keep it right, all of them of
 * one reader: another one has a page of their own, which this is called for anew. `send`, the page's one sender,
 * sends its acts. Once nobody is signed in `leave` is called, with the organisation whose page it was, where
 * that was ever known.
 */
export function overviewOf(
  credentials: Credentials,
  send: Send,
  leave: (organisation: string | undefined) => void,
): { readonly first: Facts; readonly calls: Omit<Calls<Facts>, "another"> } {
  const rows = new Rows();
  const isNew = asksWhetherNew(credentials);
  const acting = telling(send, rows);
  let org = "";
  let frame: Pick<Facts, "organisation" | "reader" | "zone"> = {
    organisation: undefined,
    reader: undefined,
    zone: "UTC",
  };
  const nothing = (): Facts => unread(frame, actsOf(credentials, org, [], acting));
  return {
    first: nothing(),
    calls: {
      who: async () => {
        const caller = await answered(readCaller(credentials));
        if (isRefused(caller)) {
          return caller;
        }
        org = caller.organisation.id;
        frame = frameOf(caller);
        return { whose: { organisation: org, actor: caller.actor }, facts: nothing() };
      },
      whole: async () => {
        const reading = rows.reading();
        const day = await answered(readDay(credentials, org, isNew));
        if (isRefused(day)) {
          return { kind: "refused", refused: day };
        }
        const acts = actsOf(credentials, org, reading(day.waiting), acting);
        return {
          kind: "read",
          facts: { ...frame, stands: standsOf(day), acts },
          place: day.place,
        };
      },
      place: () => answered(readPlace(credentials, org)),
      looksAgain: rows.looksAgain,
      signedOut: () => {
        leave(org === "" ? undefined : org);
      },
    },
  };
}
