// SPDX-License-Identifier: Apache-2.0
// The open cards of an organisation and the asks that wait for a reader, as the server lists them, and
// what Overview's adapter lacks, all invented: for the tests of that adapter.
import type { AskedCard, ListedAsk, Waiting } from "firstorder/contracts/asks-page";
import type { ListedCard } from "firstorder/contracts/cards-page";

import type { Lacking } from "../../src/pages/overview/adapter/lacking.ts";
import type { Done } from "../../src/shell/port.ts";
import { type Answers, CARD, PEOPLE } from "./card.ts";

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

/** Returns the card of an ask as the list of the asks tells it: the one of this number, on a board. Its revision counts the lines about it, and is no revision of its brief. */
export function askedCard(number: number, board = "platform"): AskedCard {
  return {
    id: `c-${String(number)}`,
    key: `QUI-${String(number)}`,
    title: "Move the billing store",
    board,
    revision: 40 + number,
  };
}

/** Returns an ask of a kind that waits for the reader, as the list tells it: the one that the line of this number put, on the card of that number, but for what is given of it. */
export function waiting(line: number, kind: string, given: Partial<ListedAsk> = {}): Waiting {
  return {
    ask: {
      line,
      ask: `k-${String(line)}`,
      to: "engineer",
      kind,
      asked: "2026-12-10T12:15:00Z",
      private: false,
      question: "Its checks passed.",
      options: [],
      card: askedCard(line),
      ...given,
    },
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

/** What a server has for its reader: the open cards, and what waits for them, `most` to a page of its list. No list and no count tells of a card on the board that is `closed` to them, and one that the policy keeps `hidden` is left out where no board is named. */
export interface Work {
  readonly cards?: readonly ListedCard[];
  readonly asks?: readonly Waiting[];
  readonly most?: number;
  readonly closed?: string;
  readonly hidden?: string;
}

/** Returns a page of a list: `most` of the things that stand after the line which is named, or its first. */
function pageOf<Item>(
  items: readonly Item[],
  lineOf: (item: Item) => number,
  most: number,
  after: string | null,
): object {
  const from = after === null ? 0 : items.findIndex((item) => String(lineOf(item)) === after) + 1;
  const held = items.slice(from, from + most);
  const last = held.at(-1);
  const truncated = from + most < items.length;
  return {
    items: held,
    count: held.length,
    total: items.length,
    truncated,
    ...(truncated && last !== undefined ? { after: String(lineOf(last)) } : {}),
  };
}

/** Returns what answers the calls of Overview's adapter for such a reader: the two lists; a card by its id, whose brief stands at its third revision; and every command as done. */
export function working({ cards = [], asks = [], most = 100, closed, hidden }: Work): Answers {
  const read = cards
    .filter(({ board }) => board !== closed)
    .toSorted((one, other) => other.created - one.created);
  const resultOf = (path: string, query: URLSearchParams): object => {
    const after = query.get("after");
    if (path === "/v1/orgs/quillmoor/asks") {
      return pageOf(asks, ({ ask, unreadable }) => (ask ?? unreadable)?.line ?? 0, most, after);
    }
    if (path === "/v1/orgs/quillmoor/cards") {
      const named = query.get("board");
      const all = read.filter(({ board }) => (named === null ? board !== hidden : board === named));
      const limit = Number(query.get("limit") ?? 100);
      return { ...pageOf(all, ({ created }) => created, limit, after), columns: columns(all) };
    }
    return { ...CARD, id: path.split("/").at(-1) };
  };
  return ({ to }) => {
    const { pathname, searchParams } = new URL(to.split(" ")[1] ?? "", "http://127.0.0.1:1");
    const result = resultOf(pathname, searchParams);
    return { ok: true, command: "read", result, next_actions: [] };
  };
}

/** Returns an act that is done, and is none of the others. */
function act(): () => Done {
  return () => Promise.resolve("done");
}

/** What the adapter lacks, invented, but for what is given of it: for a page that Jun Hale reads, who has three projects, on a day when a repository is connected and, for all that is given, no piece was ever at work. */
export function lacking(given: Partial<Lacking> = {}): Lacking {
  return {
    reader: "Jun Hale",
    organisation: "Quillmoor",
    zone: "Europe/Lisbon",
    search: () => Promise.resolve([]),
    pieceAt: (key) => `#${key}`,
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
