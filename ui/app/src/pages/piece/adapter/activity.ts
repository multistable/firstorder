// SPDX-License-Identifier: Apache-2.0
// What happened to a piece, from the lines of the feed about its card.
import type { FeedItem } from "firstorder/contracts/feed";

import type { Lacking } from "./lacking.ts";
import type { Entry, Piece, Standing } from "../port.ts";
import { type PieceRead, textOf } from "./read.ts";
import { addressee } from "./standing.ts";

/** How many of the last entries are drawn: as many as the longest of the signed boards. */
const DRAWN = 6;

/** What every entry of a line has. */
interface Told {
  readonly line: FeedItem;
  readonly at: string;
  /** The name of who did it. */
  readonly by: string;
}

/** Returns the entry of a question that the agent asked, once it is settled: an open one stands at the head of the page. */
function asked({ card }: PieceRead, { line, at }: Told, lacking: Lacking): Entry | undefined {
  const ask = card.asks.find((one) => one.ask === textOf(line, "ask"));
  const to = addressee(card, ask?.to ?? "");
  return ask?.settled === undefined || ask.put?.kind !== "question" || to === undefined
    ? undefined
    : { kind: "asked", at, to: lacking.name(to), says: ask.put.question };
}

/** Returns the entry of an answer: its words, or the text of the option that it chose. */
function answered(
  { card }: PieceRead,
  { line, at, by }: Told,
  lacking: Lacking,
): Entry | undefined {
  const ask = card.asks.find((one) => one.ask === textOf(line, "ask"));
  const chosen = ask?.put?.options.find(({ key }) => key === textOf(line, "option"));
  const says = textOf(line, "words") ?? chosen?.text;
  const reached = lacking.reached(ask?.ask ?? "");
  return says === undefined || ask?.put?.kind !== "question"
    ? undefined
    : { kind: "answered", at, by, says, ...(reached === undefined ? {} : { reached }) };
}

/** Returns the entry of a comment as it was last written, but for one that was withdrawn, one that the reader may not read, and the brief. */
function comment({ card }: PieceRead, { line, at, by }: Told, lacking: Lacking): Entry | undefined {
  const written = card.comments.find((one) => one.comment === textOf(line, "comment"));
  if (written?.body === undefined || written.standing !== "stands") {
    return undefined;
  }
  const reached = lacking.reached(written.comment);
  return written.comment === card.brief?.comment
    ? undefined
    : {
        kind: "comment",
        at,
        by,
        says: written.body,
        ...(reached === undefined ? {} : { reached }),
      };
}

/** Returns the entry of a line, or nothing for one that no signed board draws. */
function entry(read: PieceRead, line: FeedItem, lacking: Lacking): Entry | undefined {
  const { at, actor } = line;
  if (at === undefined || actor === undefined) {
    return undefined;
  }
  const told = { line, at, by: lacking.name(actor) };
  switch (line.kind) {
    case "card.created":
      return { kind: "created", at, by: lacking.name(read.card.reporter) };
    case "note.added":
      return { kind: "note", at, says: textOf(line, "text") ?? "" };
    case "card.taken":
      return { kind: "taken-over", at, by: told.by };
    case "tag.added":
      if (textOf(line, "name") === "paused") {
        return { kind: "paused", at, by: told.by };
      }
      return textOf(line, "name") === "quarantined" ? { kind: "quarantined", at } : undefined;
    case "ask.put":
      return asked(read, told, lacking);
    case "ask.answered":
      return answered(read, told, lacking);
    case "comment.added":
      return comment(read, told, lacking);
    default:
      return undefined;
  }
}

/** Returns what stands after the last line where a piece stands so: nothing, that no agent started it, or where the agent's work is saved. */
function after({ kind }: Standing, lacking: Lacking): Entry[] {
  switch (kind) {
    case "waiting":
    case "brief":
      return [{ kind: "unstarted" }];
    case "taken-over":
      return [{ kind: "saved", branch: lacking.saved }];
    case "question":
    case "paused":
    case "quarantined":
    case "answered":
      return [];
  }
}

/** Returns the last of what happened, the oldest first, and whether more did before. */
export function activityOf(
  read: PieceRead,
  standing: Standing,
  lacking: Lacking,
): Pick<Piece, "activity" | "earlier"> {
  const entries = read.lines
    .map((line) => entry(read, line, lacking))
    .filter((one) => one !== undefined)
    .concat(after(standing, lacking));
  return { activity: entries.slice(-DRAWN), earlier: entries.length > DRAWN };
}
