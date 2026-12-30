// SPDX-License-Identifier: Apache-2.0
// Where a piece stands, from what the server says of its card.
import type { AskPut, CardView } from "firstorder/contracts/card-view";

import type { Lacking } from "./lacking.ts";
import type { Standing } from "../port.ts";
import { lastLine, type PieceRead, textOf } from "./read.ts";

/** Returns the actor whom words or an ask are for, or nothing where they are for more than one. */
export function addressee(card: CardView, to: string): string | undefined {
  switch (to) {
    case "reporter":
      return card.reporter;
    case "engineer":
      return card.engineer;
    default:
      return undefined;
  }
}

/** Returns the open ask of a kind that waits for the reader, as it was put, with the instant that it was put at. */
export function openAsk(
  { card, lines }: PieceRead,
  kind: string,
  reader: string,
): (AskPut & { readonly asked: string }) | undefined {
  const open = card.asks.find(
    ({ settled, put, to }) =>
      settled === undefined &&
      put?.kind === kind &&
      (to === "everyone" || addressee(card, to) === reader),
  );
  const asked = lastLine(lines, "ask.put", "ask", open?.ask ?? "")?.at;
  return open?.put === undefined || asked === undefined ? undefined : { ...open.put, asked };
}

/** The tags that say that a piece is held, the graver first. */
const HOLDS = ["quarantined", "paused"] as const;

/** Returns whether a card carries a tag that has an effect. */
function tagged({ tags }: CardView, name: string): boolean {
  return tags.some((tag) => tag.name === name && !tag.plain);
}

/** Returns where a closed piece stands: the one that closed with an answer has a signed board, and no other. */
function closedAs({ card, lines }: PieceRead, lacking: Lacking): Standing | undefined {
  const answer = lines.findLast(({ kind }) => kind === "card.closed");
  return card.closed?.how === "answer" && answer !== undefined
    ? {
        kind: "answered",
        at: card.closed.at,
        answer: textOf(answer, "words") ?? "",
        evidence: lacking.evidence,
      }
    : undefined;
}

/** Returns where a stopped or a paused piece stands, by the line that tagged it so. */
function held({ card, lines }: PieceRead, lacking: Lacking): Standing | undefined {
  const name = HOLDS.find((tag) => tagged(card, tag));
  const line = name === undefined ? undefined : lastLine(lines, "tag.added", "name", name);
  if (line?.at === undefined || line.actor === undefined) {
    return undefined;
  }
  return name === "quarantined"
    ? { kind: "quarantined", at: line.at, why: lacking.stopped }
    : { kind: "paused", by: lacking.name(line.actor), at: line.at };
}

/** Returns where a piece stands that waits for the reader's answer or acceptance. */
function asking(read: PieceRead, lacking: Lacking): Standing | undefined {
  const question = openAsk(read, "question", lacking.reader);
  if (question !== undefined && question.options.length > 0) {
    return {
      kind: "question",
      asked: question.asked,
      question: question.question,
      options: question.options.map(({ key, text }) => ({
        option: key,
        says: text,
        recommended: key === question.recommend,
      })),
    };
  }
  const acceptance = openAsk(read, "acceptance", lacking.reader);
  return acceptance === undefined || read.card.brief === undefined
    ? undefined
    : { kind: "brief", asked: acceptance.asked, why: acceptance.question };
}

/** Returns where a piece stands, or nothing where no signed board draws how it does. */
export function standingOf(read: PieceRead, lacking: Lacking): Standing | undefined {
  const { card } = read;
  if (card.closed !== undefined) {
    return closedAs(read, lacking);
  }
  if (HOLDS.some((tag) => tagged(card, tag))) {
    return held(read, lacking);
  }
  if (card.holder.who === "person") {
    const mine = "actor" in card.holder && card.holder.actor === lacking.reader;
    return mine ? { kind: "taken-over" } : undefined;
  }
  return (
    asking(read, lacking) ?? (card.role === "waiting_to_start" ? { kind: "waiting" } : undefined)
  );
}
