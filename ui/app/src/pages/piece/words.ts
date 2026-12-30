// SPDX-License-Identifier: Apache-2.0
// The words that a piece's page says of its port's facts, each as the signed boards write it.
import { clock, joined } from "../../shell/when.ts";
import type { Entry, PiecePort, Standing } from "./port.ts";

/** Returns who a person is to the reader: `you`, or their name. */
export function named(person: string, reader: string): string {
  return person === reader ? "you" : person;
}

/** Returns what a piece has spent of what it may, as `$6 of $30`. */
export function money({ piece }: PiecePort): string {
  const [spend, limit] = [piece.spend, piece.limit].map((dollars) =>
    dollars.toLocaleString("en-US"),
  );
  return joined(`$${String(spend)}`, "of", `$${String(limit)}`);
}

/** Returns when a comment's words will reach the agent. A closed piece has none to reach, and says nothing. */
export function help({ kind }: Standing): string {
  switch (kind) {
    case "question":
      return "Your words reach the agent when it next works.";
    case "waiting":
    case "brief":
      return "Your words reach the agent when it starts.";
    case "paused":
      return "Your words reach the agent when it resumes.";
    case "taken-over":
      return "Your words reach the agent when you hand it back.";
    case "quarantined":
      return "Your words reach the agent when it is cleared.";
    case "answered":
      return "";
  }
}

/** An entry that one line says. */
export type Line = Exclude<Entry, { readonly kind: "asked" | "answered" | "comment" }>;

/** Returns what an entry's line says, and as which kind of line the kit draws it. */
export function line(entry: Line): {
  readonly kind: "note" | "act" | "nothing";
  readonly says: string;
} {
  switch (entry.kind) {
    case "note":
      return { kind: "note", says: entry.says };
    case "created":
      return { kind: "act", says: `${entry.by} asked for it` };
    case "unstarted":
      return { kind: "nothing", says: "No agent has started it yet." };
    case "paused":
      return { kind: "act", says: `${entry.by} paused it` };
    case "taken-over":
      return { kind: "act", says: `${entry.by} took it over` };
    case "saved":
      return { kind: "act", says: `The agent's last work is saved on the branch ${entry.branch}.` };
    case "quarantined":
      return { kind: "act", says: "The platform stopped it" };
  }
}

/** Returns whether what a person wrote reached the agent, and when. */
export function reached(at: string | undefined, zone: string): string {
  return at === undefined ? "not yet reached" : `reached the agent at ${clock(at, zone)}`;
}
