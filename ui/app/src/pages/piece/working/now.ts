// SPDX-License-Identifier: Apache-2.0
// What an agent at work does now, told from its turn: the sentence under the title, and the line among
// what happened. Neither ticks: each is judged at the instant that the port gives.
import { isLit } from "firstorder-kit/live";

import type { FramePort } from "../../../shell/port.ts";
import { joined, listed } from "../../../shell/when.ts";
import type { Entry, Standing, Turn } from "../port.ts";

/** Returns when an agent was last heard of, or nothing where its turn has none that runs. */
export function heardOf(turn: Turn): string | undefined {
  return "heard" in turn ? turn.heard : undefined;
}

/** Returns how an agent's turn stands, in one sentence: what it does, where it is heard of, and otherwise the plainest thing that is known. */
export function saysOf(turn: Turn, { now, zone }: Pick<FramePort, "now" | "zone">): string {
  const at = (instant: string): string => listed([instant], now, zone).join("");
  switch (turn.stands) {
    case "claimed":
      return `Starting since ${at(turn.at)}`;
    case "running":
      if (!isLit({ heard: turn.heard, now })) {
        return `Not heard since ${at(turn.heard)}`;
      }
      return turn.does === undefined ? "Working" : `${joined("Working", "·")} ${turn.does.says}`;
    case "stopping":
      return `Stopping since ${at(turn.at)}`;
    case "lost":
      return `Lost at ${at(turn.at)}, waits for another try`;
  }
}

/** What an agent does now, as a line among what happened. */
export interface Now {
  readonly kind: "now";
  readonly at: string;
  readonly says: string;
}

/**
 * Returns what happened, and among it what the agent does now, by the time that it does it since. Where
 * the agent's newest note says the same, that note is the line, so that the words are said once. Of an
 * agent that is not heard of any more the line is a note, as any other, since nothing says that it is
 * still so.
 */
export function withNow(
  activity: readonly Entry[],
  standing: Standing,
  now: string,
): readonly (Entry | Now)[] {
  const turn = standing.kind === "working" ? standing.turn : undefined;
  if (turn === undefined || !("does" in turn) || turn.does === undefined) {
    return activity;
  }
  const { says, since } = turn.does;
  const kind = isLit({ heard: turn.heard, now }) ? "now" : "note";
  const lines: readonly (Entry | Now)[] = activity;
  const newest = lines.findLastIndex((one) => one.kind === "note");
  const note = lines[newest];
  if (note?.kind === "note" && note.says === says) {
    return lines.with(newest, { kind, at: note.at, says });
  }
  const later = lines.findIndex((one) => "at" in one && Date.parse(one.at) > Date.parse(since));
  return lines.toSpliced(later === -1 ? lines.length : later, 0, { kind, at: since, says });
}
