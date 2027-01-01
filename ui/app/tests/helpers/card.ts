// SPDX-License-Identifier: Apache-2.0
// A card as the server answers it, its lines, and what the piece's adapter lacks, all invented: for the
// tests of the adapter, with a browser and without.
import type { CallerView } from "firstorder/contracts/caller";
import type { AskPut, AskView, CardView, CommentView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { PERMISSION_VALUES } from "firstorder/contracts/permissions";

import type { Lacking } from "../../src/pages/piece/adapter/lacking.ts";

/** The card's people and its agent, each by their actor's id. Two of the people have one name. */
export const PEOPLE = {
  mira: "a-mira",
  jun: "a-jun",
  namesake: "a-jun-2",
  tomas: "a-tomas",
  agent: "a-agent",
};

const NAMES: Readonly<Record<string, string>> = {
  [PEOPLE.mira]: "Mira Okafor",
  [PEOPLE.jun]: "Jun Hale",
  [PEOPLE.namesake]: "Jun Hale",
  [PEOPLE.tomas]: "Tomás Reyes",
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

/** What the adapter lacks, invented: for a reader who may do everything, but for what is given of that. */
export function lacking(may: Partial<Lacking["may"]> = {}): Lacking {
  return {
    may: {
      role: "member",
      holds: PERMISSION_VALUES,
      answers: ["k-1", "k-2", "k-3", "k-4"],
      ...may,
    },
    name: (actor) => NAMES[actor] ?? actor,
    within: [{ name: "Platform", href: "#platform" }],
    spend: 110,
    limit: 120,
    saved: "saved/PLT-28",
    evidence: ["queries/refunds.sql"],
    // the ask `k-1` and the comment `m-5` reached the agent, and nothing else did
    reached: (words) => (["k-1", "m-5"].includes(words) ? "2026-12-10T09:30:00Z" : undefined),
    search: () => Promise.resolve([]),
  };
}

/** A request that was made: its method and its path, with its query; its body; and its key where it is a command. */
export interface Asked {
  readonly to: string;
  readonly body: unknown;
  readonly key: string | null;
}

/** What answers a request: an envelope, the lines of a page, or nothing at all. */
export type Answers = (asked: Asked) => object | readonly object[] | "nothing";

/** A refusal as the server writes one: of a card that a hold stops from being taken over. */
export const REFUSED = {
  ok: false,
  command: "take",
  error: {
    code: "held",
    class: "conflict",
    message: "A hold on the card stops it.",
    retryable: false,
  },
  fix: "Clear the hold first.",
  next_actions: [],
};

/** What the server answers where its store went as a command was being kept: nobody knows whether it was. */
export const BUSY = {
  ok: false,
  command: "comment",
  error: {
    code: "busy",
    class: "transient",
    message: "The connection to the store went. Send the same command again under its key.",
    retryable: true,
  },
  fix: "Send the same request again, under the same key, once the store answers.",
  next_actions: [],
};

/** Returns what gives each answer once, in their order, and none after them. */
export function inTurn(...answers: readonly ReturnType<Answers>[]): Answers {
  const left = [...answers];
  return () => left.shift() ?? "nothing";
}

/** Returns what answers a reading of a card with its lines, `most` to a page of the feed, for a `caller`, who is `CALLER` where none is given, and every command as done. */
export function reading(
  card: CardView,
  lines: readonly FeedItem[],
  { most = 500, caller = CALLER }: { readonly most?: number; readonly caller?: CallerView } = {},
): Answers {
  return ({ to }) => {
    if (to.startsWith("GET /v1/orgs/quillmoor/feed")) {
      const after = Number(/after=(\d+)/u.exec(to)?.[1] ?? 0);
      const page = lines.slice(after, after + most);
      const why = after + most < lines.length ? "limit" : "closed";
      return [...page.map((item) => ({ item })), { end: { why, after: after + page.length } }];
    }
    const result = to === "GET /v1/caller" ? caller : card;
    return { ok: true, command: "read", result, next_actions: [] };
  };
}
