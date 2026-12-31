// SPDX-License-Identifier: Apache-2.0
// What an agent at work does now, told from its turn and from what happened: the sentence under the title,
// and the line among what happened. Neither ticks: the lamp is judged as the page is drawn, by the instant
// of the server's answer, and an open page keeps it until the piece is read again.
import { type Heard, isLit } from "firstorder-kit/live";

import type { FramePort } from "../../../shell/port.ts";
import { joined, listed } from "../../../shell/when.ts";
import type { Entry, Standing, Turn } from "../port.ts";

/** What an agent does now, as a line among what happened. */
export interface Now {
  readonly kind: "now";
  readonly at: string;
  readonly says: string;
}

/** What an agent does now, and the place among what happened of the note that says it, where one does. */
interface DoesNow {
  readonly line: Now;
  readonly note: number | undefined;
}

/** Returns when an agent's turn host last reported and the instant to judge that by, both of one answer of the server's. A turn that tells of no agent that runs has no report to judge. */
export function heardOf(turn: Turn): Heard {
  return "heard" in turn
    ? { heard: turn.heard, now: turn.asOf }
    : { heard: undefined, now: turn.at };
}

/**
 * Returns what an agent does now, where its turn says that. The newest note of that turn says it where the
 * note came after what was reported, or where the words reported are the note's own, whole or cut: the
 * words and the instant are then the note's. They are otherwise those reported. A note from a person's
 * laptop, and one from before the turn began, are of another agent's work or of an earlier turn's, and say
 * nothing of this one's.
 */
function nowOf(turn: Turn, activity: readonly Entry[]): DoesNow | undefined {
  if (!("does" in turn) || turn.does === undefined) {
    return undefined;
  }
  const { says, since } = turn.does;
  const began = Date.parse(turn.began);
  const newest = activity.findLastIndex(
    (one) => one.kind === "note" && one.of === undefined && Date.parse(one.at) >= began,
  );
  const note = activity[newest];
  if (
    note?.kind === "note" &&
    (Date.parse(note.at) > Date.parse(since) || note.says.startsWith(says))
  ) {
    return { line: { kind: "now", at: note.at, says: note.says }, note: newest };
  }
  return { line: { kind: "now", at: since, says }, note: undefined };
}

/** Returns how an agent's turn stands, in one sentence: what it does, where its lamp is lit, and otherwise the plainest thing that is known. */
export function saysOf(
  turn: Turn,
  activity: readonly Entry[],
  { now, zone }: Pick<FramePort, "now" | "zone">,
): string {
  const at = (instant: string): string => listed([instant], now, zone).join("");
  switch (turn.stands) {
    case "claimed":
      return `Starting since ${at(turn.at)}`;
    case "running": {
      if (!isLit(heardOf(turn))) {
        return `Not heard since ${at(turn.heard)}`;
      }
      const does = nowOf(turn, activity);
      return does === undefined ? "Working" : `${joined("Working", "·")} ${does.line.says}`;
    }
    case "stopping": {
      const quiet = turn.heard !== undefined && !isLit(heardOf(turn));
      const instants = quiet ? [turn.at, turn.heard] : [turn.at];
      return `Stopping since ${listed(instants, now, zone).join(", not heard since ")}`;
    }
    case "lost":
      return `Lost at ${at(turn.at)}, waits for another try`;
  }
}

/**
 * Returns what happened, and among it what the agent does now: the note that says it or, where none does,
 * a line of its own, by the time that the agent does it since. Where the lamp is out nothing says that the
 * agent still does it: a note stays a note, and what no note says is not listed.
 */
export function withNow(activity: readonly Entry[], standing: Standing): readonly (Entry | Now)[] {
  const turn = standing.kind === "working" ? standing.turn : undefined;
  const does = turn !== undefined && isLit(heardOf(turn)) ? nowOf(turn, activity) : undefined;
  if (does === undefined) {
    return activity;
  }
  const { line, note } = does;
  const lines: readonly (Entry | Now)[] = activity;
  if (note !== undefined) {
    return lines.with(note, line);
  }
  const since = Date.parse(line.at);
  const later = lines.findIndex((one) => "at" in one && Date.parse(one.at) > since);
  return lines.toSpliced(later === -1 ? lines.length : later, 0, line);
}
