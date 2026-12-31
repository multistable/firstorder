// SPDX-License-Identifier: Apache-2.0
// The open cards of an organisation as the server lists them, and what Overview's adapter lacks, all
// invented: for the tests of that adapter.
import type { ListedCard } from "firstorder/contracts/cards-page";

import type { Lacking } from "../../src/pages/overview/adapter/lacking.ts";
import type { Done } from "../../src/shell/port.ts";
import { type Answers, PEOPLE } from "./card.ts";

/** Returns a card as the list tells it: the one that the line of this number created, on a board, in a role. */
export function listed(created: number, board: string, role: string): ListedCard {
  return {
    id: `c-${String(created)}`,
    key: `QUI-${String(created)}`,
    board,
    created,
    revision: 1,
    title: "Move the billing store",
    role,
    since: "2026-12-10T09:00:00Z",
    holder: { who: "program" },
    owner: PEOPLE.mira,
    reporter: PEOPLE.mira,
    tags: [],
  };
}

/** Returns the count of each role that some of these cards stand in, as every page of their list says it. */
function columns(cards: readonly ListedCard[]): object[] {
  return [...new Set(cards.map(({ role }) => role))].map((role) => ({
    role,
    cards: cards.filter((card) => card.role === role).length,
    oldest: "2026-12-10T09:00:00Z",
  }));
}

/** Returns what answers the list of an organisation's open cards, the newest first and `most` to a page, for a reader to whom one board may be `closed`: no page and no count tells of a card there. */
export function listing(
  cards: readonly ListedCard[],
  { most = 100, closed }: { readonly most?: number; readonly closed?: string } = {},
): Answers {
  const read = cards
    .filter(({ board }) => board !== closed)
    .toSorted((one, other) => other.created - one.created);
  return ({ to }) => {
    const asked = /^GET \/v1\/orgs\/quillmoor\/cards(?:\?after=(\d+))?$/u.exec(to);
    if (asked === null) {
      return "nothing";
    }
    const before = Number(asked[1] ?? Number.POSITIVE_INFINITY);
    const rest = read.filter(({ created }) => created < before);
    const items = rest.slice(0, most);
    const truncated = most < rest.length;
    const result = {
      items,
      count: items.length,
      total: read.length,
      truncated,
      ...(truncated ? { after: String(items.at(-1)?.created) } : {}),
      columns: columns(read),
    };
    return { ok: true, command: "cards", result, next_actions: [] };
  };
}

/** Returns an act that is done, and is none of the others. */
function act(): () => Done {
  return () => Promise.resolve("done");
}

/** What the adapter lacks, invented, but for what is given of it: for a page that Jun Hale reads, who has three projects, on a day when a repository is connected, nothing waits for him and, for all that is given, no piece was ever at work. */
export function lacking(given: Partial<Lacking> = {}): Lacking {
  return {
    reader: "Jun Hale",
    organisation: "Quillmoor",
    zone: "Europe/Lisbon",
    search: () => Promise.resolve([]),
    asks: [],
    answers: { signOff: act(), accept: act(), takeOver: act(), answer: act() },
    raise: act(),
    passOn: act(),
    projects: [
      { project: "platform", name: "Platform", href: "#platform" },
      { project: "storefront", name: "Storefront", href: "#storefront" },
      { project: "payroll", name: "Payroll", href: "#payroll" },
    ],
    connected: true,
    connect: undefined,
    everAtWork: false,
    paused: undefined,
    ...given,
  };
}
