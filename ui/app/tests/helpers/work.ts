// SPDX-License-Identifier: Apache-2.0
// The boards and the open cards of an organisation, and the asks that wait for a reader, as the server lists
// them, all invented: for the tests of Overview's adapter.
import type { AskedCard, ListedAsk, Waiting } from "firstorder/contracts/asks-page";
import type { Board, BoardSpec } from "firstorder/contracts/boards";
import type { CallerView } from "firstorder/contracts/caller";
import type { CardView } from "firstorder/contracts/card-view";
import type { ListedCard } from "firstorder/contracts/cards-page";
import type { FeedItem } from "firstorder/contracts/feed";

import { type Answers, CALLER, CARD, CREATED, IN_LINE, PEOPLE } from "./card.ts";

/** Returns a board as the server lists it, with what its spec says and whether the default board's word hides it. */
export function boardOf(id: string, spec: BoardSpec, hidden = false): Board {
  return {
    id,
    etag: "e-1",
    generation: 1,
    spec,
    defaults: { hidden: { value: hidden, from: "binary" } },
    status: { observed: 1, conditions: [] },
  };
}

/** The three boards of the organisation. */
const BOARDS = [
  boardOf("platform", { name: "Platform" }),
  boardOf("storefront", { name: "Storefront" }),
  boardOf("payroll", { name: "Payroll" }),
];

/** Returns a line of the organisation's own, as that of its making is: it is about no card. */
function own({ card: _card, revision: _revision, ...line }: FeedItem): FeedItem {
  return { ...line, kind: "organisation.created" };
}

/** A line of the feed about no card, and one about a card. */
export const LINES = { made: own(CREATED), work: CREATED };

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

/** What a server has for its reader: the boards, the open cards, what waits for them and the lines of the log, `most` to a page of each list. No list and no count tells of the board that is `closed` to them, or of a card on it, and the list of every board's cards leaves out those on a hidden one. The card of the id `unbriefed` has no brief; that of any other stands at the revision `brief`, or else at one further on than the card's number. `place` is the number of the log's last line. */
export interface Work {
  readonly caller?: CallerView;
  readonly boards?: readonly Board[];
  readonly cards?: readonly ListedCard[];
  readonly asks?: readonly Waiting[];
  readonly lines?: readonly FeedItem[];
  readonly most?: number;
  readonly closed?: string;
  readonly unbriefed?: string;
  readonly brief?: number;
  readonly place?: number;
}

/** Returns a page of a list: `most` of the things that stand after the line which is named, or its first. */
function pageOf<Item>(
  items: readonly Item[],
  lineOf: (item: Item) => number | string,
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

/** Returns a card as it is read by its id: with a brief at a revision, which is one further on than the card's number where none is given, or with none. */
function readCard(id: string, briefed: boolean, revision = Number(id.slice(2)) + 1): CardView {
  const { brief, ...card } = CARD;
  return brief === undefined || !briefed
    ? { ...card, id }
    : { ...card, id, brief: { ...brief, revision } };
}

/** Returns what is read beside a card: one of these boards by its id, or why a card waits; or nothing, where the path names neither. */
function besideOf(path: string, boards: readonly Board[]): object | undefined {
  const [list, id, read] = path.split("/").slice(4);
  if (list === "boards") {
    return boards.find((one) => one.id === id);
  }
  return read === "why" ? { ...IN_LINE, since: { at: "2026-12-10T09:00:00Z" } } : undefined;
}

/** Returns the refusal of a command that expects another revision than its card's, as the server writes it. */
function stale(revision: number, expected: string): object {
  return {
    ok: false,
    command: "check",
    error: {
      code: "stale",
      class: "conflict",
      message: `The card is at revision ${String(revision)}, and the command expected ${expected}. Read the card again, and send what is still wanted under a new key.`,
      retryable: false,
    },
    fix: "Read the card again and decide on it as it stands; send what is still wanted under a new key, expecting the revision that its card view now shows.",
    next_actions: [],
  };
}

/** Returns a page of the feed: the lines that stand after the number given, and how the page ended. */
function feedOf(lines: readonly FeedItem[], most: number, after: number): readonly object[] {
  const held = lines.slice(after, after + most);
  const why = after + most < lines.length ? "limit" : "closed";
  return [...held.map((item) => ({ item })), { end: { why, after: after + held.length } }];
}

/** Returns the number of the line that put an ask, by which the list goes on after it. */
function putAt({ ask, unreadable }: Waiting): number {
  return (ask ?? unreadable)?.line ?? 0;
}

/** Returns what answers the calls of Overview's adapter for such a reader: who they are; the three lists and the feed; a card by its id, with why it waits, and a board by its; and every command as done, but one that expects another revision than an ask's card is at. */
export function working({
  caller = CALLER,
  boards = BOARDS,
  cards = [],
  asks = [],
  lines = [],
  most = 100,
  closed,
  unbriefed,
  brief,
  place = 40,
}: Work): Answers {
  const hidden = new Set(boards.filter(({ spec }) => spec.hidden === true).map(({ id }) => id));
  const resultOf = (path: string, query: URLSearchParams, id: string): object => {
    const after = query.get("after");
    const limit = Number(query.get("limit") ?? most);
    switch (path) {
      case "/v1/caller":
        return caller;
      case "/v1/orgs/quillmoor/asks":
        return { ...pageOf(asks, putAt, limit, after), boards: [], place };
      case "/v1/orgs/quillmoor/boards": {
        const open = boards.filter((one) => one.id !== closed);
        return pageOf(open, (one) => one.id, limit, after);
      }
      case "/v1/orgs/quillmoor/cards": {
        const on = query.get("board");
        const all = cards
          .filter(({ board }) => (on === null ? !hidden.has(board) : board === on))
          .filter(({ board }) => board !== closed)
          .toSorted((one, other) => other.created - one.created);
        return { ...pageOf(all, ({ created }) => created, limit, after), columns: columns(all) };
      }
      default:
        return besideOf(path, boards) ?? readCard(id, id !== unbriefed, brief);
    }
  };
  return ({ to }) => {
    const { pathname, searchParams } = new URL(to.split(" ")[1] ?? "", "http://127.0.0.1:1");
    if (pathname === "/v1/orgs/quillmoor/feed") {
      return feedOf(lines, most, Number(searchParams.get("after") ?? 0));
    }
    const id = pathname.split("/")[5] ?? "";
    const at = asks.find(({ ask }) => ask?.card.id === id)?.ask?.card.revision;
    const expected = searchParams.get("expect");
    if (at !== undefined && expected !== null && expected !== String(at)) {
      return stale(at, expected);
    }
    const result = resultOf(pathname, searchParams, id);
    return { ok: true, command: "read", result, next_actions: [] };
  };
}
