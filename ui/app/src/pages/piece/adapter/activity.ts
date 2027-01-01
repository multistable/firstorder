// SPDX-License-Identifier: Apache-2.0
// What happened to a piece, from the lines of the feed about its card. What the boards do not mark is left
// out: words that are private, or held back, and those of an extension, of an automation and of the program.
import type { CardView, KnownAddressee } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";

import type { Asking, Author, Entry, Standing } from "../port.ts";
import { type Names, type PieceRead, textOf } from "./read.ts";
import { isHeldBy, pausesOf } from "./standing.ts";

/** What the entries of a piece are told from. */
interface From {
  readonly read: PieceRead;
  readonly standing: Standing;
  /** The ask that the page draws by itself, which is not told among what happened. */
  readonly ask: Asking | undefined;
}

/** A line that someone wrote or did, and when. */
interface Told {
  readonly line: FeedItem;
  readonly at: string;
  readonly actor: string;
}

/** Returns the actor whom an ask is for, or nothing where it is for more than one. */
function addressee(card: CardView, to: string): string | undefined {
  switch (to) {
    case "reporter" satisfies KnownAddressee:
      return card.reporter;
    case "engineer" satisfies KnownAddressee:
      return card.engineer;
    default:
      return undefined;
  }
}

/**
 * Returns who wrote a line's words, by the door that they came through, as board judges it: a door that
 * this release does not know is an agent's. Nothing for an extension, an automation and the platform, whose
 * words no signed board says how to tell.
 */
function authorOf({ line: { via = "" }, actor }: Told, names: Names): Author | undefined {
  switch (via) {
    case "page":
    case "cli":
    case "linear":
    case "slack":
      return {
        kind: names.given(actor) === undefined ? "part" : "person",
        name: names.opens(actor),
      };
    case "laptop":
      return { kind: "agent", of: names.opens(actor) };
    case "extension":
    case "automation":
    case "engine":
      return undefined;
    default:
      return { kind: "agent" };
  }
}

/** Returns the question that a line is about, as it was put, with whom it was for; nothing of a private one, nor of an ask of another kind. */
function questionOf({ card }: PieceRead, line: FeedItem) {
  const ask = card.asks.find((one) => one.ask === textOf(line, "ask"));
  const isTold = ask?.private === false && ask.put?.kind === "question";
  return isTold && ask.put !== undefined ? { ask: ask.ask, to: ask.to, put: ask.put } : undefined;
}

/** Returns the entry of a question, settled or open, but for the one that the page draws by itself. */
function asked({ read, ask: drawn }: From, told: Told): Entry | undefined {
  const { card, names } = read;
  const question = questionOf(read, told.line);
  const by = authorOf(told, names);
  if (question === undefined || by === undefined || question.ask === drawn?.ask) {
    return undefined;
  }
  const to = addressee(card, question.to);
  return {
    kind: "asked",
    at: told.at,
    by,
    to: to === undefined ? undefined : names.said(to),
    says: question.put.question,
  };
}

/** Returns the entry of an answer: its words, or the text of the option that it chose. */
function answered({ read }: From, told: Told): Entry | undefined {
  const { line, at } = told;
  const question = questionOf(read, line);
  const chosen = question?.put.options.find(({ key }) => key === textOf(line, "option"));
  const says = textOf(line, "words") ?? chosen?.text;
  const by = authorOf(told, read.names);
  return question === undefined || says === undefined || by === undefined
    ? undefined
    : { kind: "answered", at, by, says };
}

/** Returns the entry of a comment as it was last written, but for one that was withdrawn, one that is private or held back, and the brief. */
function comment({ read: { card, names } }: From, told: Told): Entry | undefined {
  const written = card.comments.find((one) => one.comment === textOf(told.line, "comment"));
  const by = authorOf(told, names);
  if (written?.body === undefined || written.standing !== "stands" || by === undefined) {
    return undefined;
  }
  const isLeftOut = written.private || written.held_for !== undefined;
  return isLeftOut || written.comment === card.brief?.comment
    ? undefined
    : { kind: "comment", at: told.at, by, says: written.body };
}

/** Returns the entry of an agent's note, with whose agent it was where it ran on a person's laptop, but for one that is private. */
function note({ read: { names } }: From, told: Told): Entry | undefined {
  const by = authorOf(told, names);
  const says = textOf(told.line, "text");
  return says === undefined || by === undefined || told.line.payload?.["private"] === true
    ? undefined
    : {
        kind: "note",
        at: told.at,
        says,
        ...(by.kind === "agent" && by.of !== undefined ? { of: by.of } : {}),
      };
}

/** Returns whether a line is one of the pauses by which its card stands paused: one that was let go is told no more. */
function isPause({ card }: PieceRead, { line, at, actor }: Told): boolean {
  return (
    textOf(line, "tag") === "paused" &&
    pausesOf(card).some((one) => one.by === actor && Date.parse(one.at) === Date.parse(at))
  );
}

/** Returns whether a line says that the person took the card over who holds it now. */
function isHold({ card, lines }: PieceRead, { line, actor }: Told): boolean {
  return isHeldBy(card, actor) && lines.findLast(({ kind }) => kind === line.kind) === line;
}

/** Returns the entry of a line, or nothing for one that no signed board draws. */
function entry(from: From, line: FeedItem): Entry | undefined {
  const { at, actor } = line;
  if (at === undefined || actor === undefined) {
    return undefined;
  }
  const { read } = from;
  const { card, names } = read;
  const told = { line, at, actor };
  switch (line.kind) {
    case "card.created":
      return { kind: "created", at, by: names.opens(card.reporter) };
    case "note.added":
      return note(from, told);
    case "card.taken":
      return isHold(read, told) ? { kind: "taken-over", at, by: names.opens(actor) } : undefined;
    case "tag.added":
      return isPause(read, told) ? { kind: "paused", at, by: names.opens(actor) } : undefined;
    case "ask.put":
      return asked(from, told);
    case "ask.answered":
      return answered(from, told);
    case "comment.added":
      return comment(from, told);
    default:
      return undefined;
  }
}

/** Returns what happened to a piece, the oldest first; and after it, of one that waits for its work to begin, why it does. */
export function activityOf(from: From): readonly Entry[] {
  const { read, standing } = from;
  const { lines, why } = read;
  const entries = lines.map((line) => entry(from, line)).filter((one) => one !== undefined);
  return standing.kind === "waiting" && why !== undefined
    ? [...entries, { kind: "unstarted", says: why.says }]
    : entries;
}
