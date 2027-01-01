// SPDX-License-Identifier: Apache-2.0
// What happened to a piece, from the lines of the feed about its card.
import type { KnownEnding } from "firstorder/contracts/events";
import type { FeedItem } from "firstorder/contracts/feed";

import type { Lacking } from "./lacking.ts";
import type { Author, Entry, Piece, Standing } from "../port.ts";
import { type PieceRead, textOf } from "./read.ts";
import { addressee, type Open } from "./standing.ts";

/** How many of the last entries are drawn: as many as the longest of the signed boards. */
const DRAWN = 6;

/** What the entries of a piece are told from. */
interface From {
  readonly read: PieceRead;
  readonly standing: Standing;
  /** The ask that the page draws by itself, which is not told among what happened. */
  readonly ask: Open | undefined;
  readonly lacking: Lacking;
}

/** A line that someone wrote or did, and when. */
interface Told {
  readonly line: FeedItem;
  readonly at: string;
  readonly actor: string;
}

/**
 * Returns who wrote a line's words, by the door that they came through, as board judges it: a door that
 * this release does not know is an agent's. Nothing for an extension and for the platform, whose words no
 * signed board says how to tell.
 */
function authorOf({ line: { via = "" }, actor }: Told, { name }: Lacking): Author | undefined {
  switch (via) {
    case "page":
    case "cli":
    case "linear":
    case "slack":
      return { kind: "person", name: name(actor) };
    case "laptop":
      return { kind: "agent", of: name(actor) };
    case "extension":
    case "engine":
      return undefined;
    default:
      return { kind: "agent" };
  }
}

/** Returns when a person's words reached the agent, by the id of what they wrote, or that they have not. An agent's have nobody to reach. */
function reachOf(
  by: Author,
  words: string,
  lacking: Lacking,
): { readonly reached?: string | false } {
  return by.kind === "person" ? { reached: lacking.reached(words) ?? false } : {};
}

/** Returns the entry of a question, settled or open, but for the one that the page draws by itself. */
function asked({ read, ask: drawn, lacking }: From, told: Told): Entry | undefined {
  const { card } = read;
  const ask = card.asks.find((one) => one.ask === textOf(told.line, "ask"));
  const by = authorOf(told, lacking);
  if (ask?.put?.kind !== "question" || by === undefined) {
    return undefined;
  }
  const to = addressee(card, ask.to);
  return drawn?.ask === ask.ask
    ? undefined
    : {
        kind: "asked",
        at: told.at,
        by,
        to: to === undefined ? undefined : lacking.name(to),
        says: ask.put.question,
      };
}

/** Returns the entry of an answer: its words, or the text of the option that it chose. */
function answered({ read: { card }, lacking }: From, told: Told): Entry | undefined {
  const { line, at } = told;
  const ask = card.asks.find((one) => one.ask === textOf(line, "ask"));
  const chosen = ask?.put?.options.find(({ key }) => key === textOf(line, "option"));
  const says = textOf(line, "words") ?? chosen?.text;
  const by = authorOf(told, lacking);
  return says === undefined || by === undefined || ask?.put?.kind !== "question"
    ? undefined
    : { kind: "answered", at, by, says, ...reachOf(by, ask.ask, lacking) };
}

/** Returns the entry of a comment as it was last written, but for one that was withdrawn, one that the reader may not read, and the brief. */
function comment({ read: { card }, lacking }: From, told: Told): Entry | undefined {
  const written = card.comments.find((one) => one.comment === textOf(told.line, "comment"));
  const by = authorOf(told, lacking);
  if (written?.body === undefined || written.standing !== "stands" || by === undefined) {
    return undefined;
  }
  return written.comment === card.brief?.comment
    ? undefined
    : {
        kind: "comment",
        at: told.at,
        by,
        says: written.body,
        ...reachOf(by, written.comment, lacking),
      };
}

/** Returns the entry of an agent's note, with whose agent it was where it ran on a person's laptop, but for one that the reader may not read. */
function note({ lacking }: From, told: Told): Entry | undefined {
  const by = authorOf(told, lacking);
  const says = textOf(told.line, "text");
  return says === undefined
    ? undefined
    : {
        kind: "note",
        at: told.at,
        says,
        ...(by?.kind === "agent" && by.of !== undefined ? { of: by.of } : {}),
      };
}

/** Returns the entry of a line, or nothing for one that no signed board draws. */
function entry(from: From, line: FeedItem): Entry | undefined {
  const { at, actor } = line;
  if (at === undefined || actor === undefined) {
    return undefined;
  }
  const { name } = from.lacking;
  const told = { line, at, actor };
  switch (line.kind) {
    case "card.created":
      return { kind: "created", at, by: name(from.read.card.reporter) };
    case "note.added":
      return note(from, told);
    case "card.taken":
      return { kind: "taken-over", at, by: name(actor) };
    case "tag.added":
      return textOf(line, "tag") === "paused" ? { kind: "paused", at, by: name(actor) } : undefined;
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

/**
 * The kinds of line that say that an agent worked: an attempt at its turn was heard to run, or it noted a
 * step. That its turn started, `turn.started`, is none of them: the line is written as the turn is offered,
 * before any pool took it.
 */
const WORK = new Set(["attempt.started", "note.added"]);

/** Returns whether a line says that a turn did its work, and ended by itself: an agent worked, though no report may have come of a turn so short. An end alone says no such thing, since a turn may be stopped, or lost, before any agent ran. */
function completed(line: FeedItem): boolean {
  return line.kind === "turn.ended" && textOf(line, "how") === ("completed" satisfies KnownEnding);
}

/** Returns whether a line says that an agent worked on the piece: by its kind, by the turn that it came through, or by how a turn ended. */
function worked(lines: readonly FeedItem[]): boolean {
  return lines.some((line) => WORK.has(line.kind) || line.via === "turn" || completed(line));
}

/** What is said of a piece that no agent worked on. */
const UNSTARTED: Entry = { kind: "unstarted", says: "No agent has started it yet." };

/** Returns what stands after the last line where a piece stands so: nothing, that no agent has started it, or where the agent's work is saved. */
function after({ read, standing, ask, lacking }: From): Entry[] {
  switch (standing.kind) {
    case "waiting":
      return worked(read.lines) ? [] : [UNSTARTED];
    case "said":
      return ask?.kind !== "acceptance" || worked(read.lines) ? [] : [UNSTARTED];
    case "taken-over":
      return worked(read.lines) ? [{ kind: "saved", branch: lacking.saved }] : [];
    case "working":
    case "paused":
    case "answered":
      return [];
  }
}

/** Returns the last of what happened, the oldest first, and whether more did before. */
export function activityOf(from: From): Pick<Piece, "activity" | "earlier"> {
  const entries = from.read.lines
    .map((line) => entry(from, line))
    .filter((one) => one !== undefined)
    .concat(after(from));
  return { activity: entries.slice(-DRAWN), earlier: entries.length > DRAWN };
}
