// SPDX-License-Identifier: Apache-2.0
// A card as the server answers it, and all that it says beside it, its lines among that, all invented: for
// the tests of the adapter, with a browser and without.
import type { CallerView } from "firstorder/contracts/caller";
import type { Waiting } from "firstorder/contracts/asks-page";
import type {
  AskPut,
  AskView,
  CardView,
  CommentView,
  MayView,
  OnCard,
} from "firstorder/contracts/card-view";
import type { CardWhy } from "firstorder/contracts/card-why";
import type { FeedItem, NamedActor } from "firstorder/contracts/feed";
import { PERMISSION_VALUES } from "firstorder/contracts/permissions";

import { answerOf, refusalOf, stale, wrote } from "./envelope.ts";

/** The card's people and its agent, each by their actor's id. Two of the people have one name. */
export const PEOPLE = {
  mira: "a-mira",
  jun: "a-jun",
  namesake: "a-jun-2",
  tomas: "a-tomas",
  agent: "a-agent",
};

/** The people as the card names them: two have no part in it. */
const ON_CARD: OnCard[] = [
  { actor: PEOPLE.jun, name: "Jun Hale", parts: ["engineer"] },
  { actor: PEOPLE.namesake, name: "Jun Hale", parts: [] },
  { actor: PEOPLE.mira, name: "Mira Okafor", parts: ["reporter", "owner", "creator"] },
  { actor: PEOPLE.tomas, name: "Tomás Reyes", parts: [] },
];

/** What a reader may do on the card who may do everything, and answer each of its asks. */
export const EVERYTHING: MayView = {
  role: "member",
  holds: [...PERMISSION_VALUES],
  answers: ["k-1", "k-2", "k-3", "k-4", "k-5"],
};

/** Returns the door that an actor's acts come through: a turn for the agent, and the page for a person. */
function door(actor: string): string {
  return actor === PEOPLE.agent ? "turn" : "page";
}

/** Returns a comment on the card, for everyone. */
export function comment(
  id: string,
  author: string,
  body: string,
  standing = "stands",
): CommentView {
  const at = "2026-12-10T09:00:00Z";
  const to = "everyone";
  const via = door(author);
  return { comment: id, author, via, at, to, private: false, body, revision: 1, standing };
}

/** A card that waits for its work to begin, with its brief handed in and nothing else. */
export const CARD: CardView = {
  id: "c-28",
  key: "PLT-28",
  board: "platform",
  number: 28,
  title: "Move the billing store",
  body: "Billing should write to 17.",
  priority: 2,
  reporter: PEOPLE.mira,
  creator: PEOPLE.mira,
  engineer: PEOPLE.jun,
  owner: PEOPLE.mira,
  holder: { who: "program" },
  role: "waiting_to_start",
  revision: 4,
  pieces: [],
  tags: [],
  links: [],
  comments: [
    comment(
      "m-brief",
      PEOPLE.agent,
      "Move the billing service's writes.\n\nThe undo is written beside it.",
    ),
  ],
  files: [],
  asks: [],
  checks: [],
  brief: { comment: "m-brief", revision: 3, at: "2026-12-10T09:00:00Z" },
  people: ON_CARD,
  may: EVERYTHING,
};

/** What a card has that somebody paused while a person holds it. */
export const STOPPED: Pick<CardView, "holder"> & Required<Pick<CardView, "paused">> = {
  paused: { by: PEOPLE.mira, via: "page", at: "2026-12-10T09:07:00Z" },
  holder: { who: "person", actor: PEOPLE.jun } as CardView["holder"],
};

/** What a card has that was closed with nothing done. */
export const CLOSED: Partial<CardView> = {
  closed: { at: "2026-12-10T09:06:00Z", how: "not_planned" },
};

/** The line that made the card. */
export const CREATED = line(1, PEOPLE.mira, "card.created", {});

/** Returns a line about the card, written at as many minutes after 09:00 as its number. */
export function line(
  seq: number,
  actor: string,
  kind: string,
  payload: FeedItem["payload"] = {},
): FeedItem {
  const at = `2026-12-10T09:${String(seq).padStart(2, "0")}:00Z`;
  return { seq, card: "c-28", revision: seq, at, actor, via: door(actor), kind, payload };
}

/** Returns an ask for the card's engineer that the card waits on, but for what is given of it. */
export function ask(
  id: string,
  kind: string,
  question: string,
  { settled, ...given }: Partial<AskPut> & Pick<AskView, "settled"> = {},
): AskView {
  const put: AskPut = {
    ask: id,
    kind,
    to: "engineer",
    private: false,
    question,
    options: [
      { key: "night", text: "At night" },
      { key: "day", text: "By day" },
    ],
    recommend: "night",
    reversible: true,
    blocking: true,
    need: "product_decision",
    ...given,
  };
  return {
    ask: id,
    to: put.to,
    private: false,
    put,
    asker: PEOPLE.agent,
    ...(settled === undefined ? {} : { settled }),
  };
}

/** Who the server says that reads the page: Jun Hale, signed in from a browser. */
export const CALLER: CallerView = {
  organisation: { id: "quillmoor", name: "Quillmoor", zone: "UTC" },
  sort: "page",
  actor: PEOPLE.jun,
  name: "Jun Hale",
  address: "jun@quillmoor.example",
  ends: "2026-12-17T14:20:00Z",
};

/** Where a card stands, as the server says it: the code of it, the sentence, and the tag that decides it, where one does. */
export type Why = Pick<CardWhy, "code" | "says" | "policy">;

/** That a card waits for a slot, in the server's words. */
export const IN_LINE: Why = {
  code: "in_line",
  says: "The card is in line. An agent starts as soon as there is room for one.",
};

/** A request that was made: its method and its path, with its query; its body; and its key where it is a command. */
export interface Asked {
  readonly to: string;
  readonly body: unknown;
  readonly key: string | null;
}

/** What answers a request: an envelope, the lines of a page, or nothing at all. */
export type Answers = (asked: Asked) => object | readonly object[] | "nothing";

/** A refusal as the server writes one: of a card that a hold stops from being taken over. */
export const REFUSED = refusalOf({
  code: "held",
  class: "conflict",
  message: "A hold on the card stops it.",
});

/** What the server answers where its store went as a command was being kept: nobody knows whether it was. */
export const BUSY = refusalOf({
  code: "busy",
  class: "transient",
  message: "The connection to the store went. Send the same command again under its key.",
  retryable: true,
});

/** Where the server answers of the reader's organisation. */
export const ORG = "GET /v1/orgs/quillmoor";

/** Returns the open asks of a card as the list of them tells each: one whose words the card leaves out without them, and without its kind. */
function listed({ asks, ...card }: CardView, lines: readonly FeedItem[]): Waiting[] {
  const { id, key, title, board, revision } = card;
  return asks
    .filter(({ settled }) => settled === undefined)
    .map(({ ask: named, to, private: isPrivate, put }) => {
      const at = lines.find(
        ({ kind, payload }) => kind === "ask.put" && payload?.["ask"] === named,
      );
      const words = put === undefined ? {} : { kind: put.kind, question: put.question };
      const recommend = put?.recommend === undefined ? {} : { recommend: put.recommend };
      return {
        ask: {
          line: at?.seq ?? 1,
          ask: named,
          to,
          asked: at?.at ?? "2026-12-10T09:00:00Z",
          private: isPrivate,
          options: put?.options ?? [],
          card: { id, key, title, board, revision },
          ...words,
          ...recommend,
        },
      };
    });
}

/** What the server says beside a card and its lines: who reads, who is `CALLER` where none is given; where the card stands; how many lines a page of the feed has, and whom it names; the number of the log's last line; and what answers a call in place of all this. */
export interface Beside {
  readonly caller?: CallerView;
  readonly why?: Why;
  readonly most?: number;
  readonly named?: readonly NamedActor[];
  readonly place?: number;
  readonly instead?: (to: string) => object | undefined;
}

/** Returns what answers a reading of a card with its lines, and every command as done in one line, the log's last, but one that expects another revision than the card is at. */
export function reading(
  card: CardView,
  lines: readonly FeedItem[],
  { caller = CALLER, why = IN_LINE, most = 500, named = [], place = 40, instead }: Beside = {},
): Answers {
  const asks = listed(card, lines);
  const results = new Map<string, object>([
    ["GET /v1/caller", caller],
    [`${ORG}/asks?limit=1`, { items: [], place }],
    [`${ORG}/asks?card=${card.id}`, { items: asks, place: place + 1 }],
    [`${ORG}/cards/${card.id}/why`, { ...why, since: { at: "2026-12-10T09:00:00Z" } }],
    [`${ORG}/boards/${card.board}`, { id: card.board, spec: { name: "Platform" } }],
  ]);
  return ({ to }) => {
    const other = instead?.(to);
    if (other !== undefined) {
      return other;
    }
    if (to.startsWith(`${ORG}/feed`)) {
      const after = Number(/after=(\d+)/u.exec(to)?.[1] ?? 0);
      const page = lines.slice(after, after + most);
      const ends = after + most < lines.length ? "limit" : "closed";
      const end = { why: ends, after: after + page.length, people: named };
      return [...page.map((item) => ({ item })), { end }];
    }
    const expected = /\?expect=(\d+)$/u.exec(to)?.[1];
    if (expected !== undefined && expected !== String(card.revision)) {
      return stale(card.revision, expected);
    }
    return to.startsWith("POST")
      ? wrote(card.revision + 1, [place], card.id)
      : answerOf(results.get(to) ?? card);
  };
}
