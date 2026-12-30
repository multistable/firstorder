// SPDX-License-Identifier: Apache-2.0
// A card as the server answers it, its lines, and what the piece's adapter lacks, all invented: for the
// tests of the adapter, with a browser and without.
import type { AskView, CardView, CommentView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import type { SettingsSpec } from "firstorder/contracts/settings";

import type { Lacking } from "../../src/pages/piece/adapter/lacking.ts";

/** The people of the card, each by their actor's id. */
export const PEOPLE = { mira: "a-mira", jun: "a-jun", tomas: "a-tomas", agent: "a-agent" };

const NAMES: Readonly<Record<string, string>> = {
  [PEOPLE.mira]: "Mira Okafor",
  [PEOPLE.jun]: "Jun Hale",
  [PEOPLE.tomas]: "Tomás Reyes",
};

/** Returns a comment on the card, for everyone. */
export function comment(
  id: string,
  author: string,
  body: string,
  standing = "stands",
): CommentView {
  const at = "2026-12-10T09:00:00Z";
  const to = "everyone";
  return { comment: id, author, via: "page", at, to, private: false, body, revision: 1, standing };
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
  return { seq, card: "c-28", revision: seq, at, actor, via: "page", kind, payload };
}

/** Returns an ask of the agent's for the card's engineer. */
export function ask(id: string, kind: string, question: string, settled?: string): AskView {
  return {
    ask: id,
    to: "engineer",
    private: false,
    put: {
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
    },
    asker: PEOPLE.agent,
    ...(settled === undefined ? {} : { settled }),
  };
}

/** What the adapter lacks, invented, for a page that Jun Hale reads; and the lacking acts that were called. */
export function lacking(called: string[] = []): Lacking {
  const act = (name: string) => () => {
    called.push(name);
    return Promise.resolve("done" as const);
  };
  return {
    reader: PEOPLE.jun,
    name: (actor) => NAMES[actor] ?? actor,
    within: [{ name: "Platform", href: "#platform" }],
    spend: 110,
    limit: 120,
    stopped: "It opened a connection that its brief does not name.",
    saved: "saved/PLT-28",
    evidence: ["queries/refunds.sql"],
    reached: (words) => (words === "k-1" ? "2026-12-10T09:30:00Z" : undefined),
    search: () => Promise.resolve([]),
    pause: act("pause"),
    resume: act("resume"),
    clear: act("clear"),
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

/** Returns what gives each answer once, in their order, and none after them. */
export function inTurn(...answers: readonly ReturnType<Answers>[]): Answers {
  const left = [...answers];
  return () => left.shift() ?? "nothing";
}

/** Returns what answers a reading of a card with its lines, `most` to a page of the feed, in an organisation whose settings are `spec`, and every command as done. */
export function reading(
  card: CardView,
  lines: readonly FeedItem[],
  { most = 500, spec = {} }: { readonly most?: number; readonly spec?: SettingsSpec } = {},
): Answers {
  return ({ to }) => {
    if (to.startsWith("GET /v1/orgs/quillmoor/feed")) {
      const after = Number(/after=(\d+)/u.exec(to)?.[1] ?? 0);
      const page = lines.slice(after, after + most);
      const why = after + most < lines.length ? "limit" : "closed";
      return [...page.map((item) => ({ item })), { end: { why, after: after + page.length } }];
    }
    const settings = to === "GET /v1/orgs/quillmoor/settings";
    const result = settings ? { spec } : card;
    return { ok: true, command: "read", result, next_actions: [] };
  };
}
