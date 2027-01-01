// SPDX-License-Identifier: Apache-2.0
// Words of a piece's page for its port's facts, each as the signed boards write it: who wrote, what a line
// says, the money. The page's other words stand in the parts that draw them.
import type { Off } from "../../shell/port.ts";
import { clock, joined } from "../../shell/when.ts";
import type { Acts, Author, Entry, Person, PiecePort, Standing, Turn } from "./port.ts";

/** Returns who a person is to the reader: `you`, or their name. */
export function named({ name, you }: Person): string {
  return you ? "you" : name;
}

/** Returns why the reader may not take an act, which the page calls by a word, or nothing where they may: their role, and the act that it does not hold (DS-KIT-002). */
export function unheld({ may }: PiecePort, act: keyof Acts, word: string): Off | undefined {
  return may.holds[act] ? undefined : { cause: `Your role, ${may.role}, does not hold`, act: word };
}

/** Returns what a piece has spent of what it may, as `$6 of $30`. */
export function money({ piece }: PiecePort): string {
  const [spend, limit] = [piece.spend, piece.limit].map((dollars) =>
    dollars.toLocaleString("en-US"),
  );
  return joined(`$${String(spend)}`, "of", `$${String(limit)}`);
}

/** When a comment's words will reach an agent whose turn stands so. */
const REACHES: Readonly<Record<Turn["stands"], string>> = {
  claimed: "Your words reach the agent when it starts.",
  running: "Your words reach the agent before it acts again.",
  stopping: "Your words reach the agent when it next works.",
  lost: "Your words reach the agent when it next works.",
};

/** Returns when a comment's words will reach the agent. A closed piece has none to reach, and says nothing. */
export function help(standing: Standing): string {
  switch (standing.kind) {
    case "working":
      return REACHES[standing.turn.stands];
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

/** An entry that holds what someone wrote. */
export type Words = Extract<Entry, { readonly kind: "asked" | "answered" | "comment" }>;

/** Returns who wrote words: a person's name, or whose agent it was. */
function writer(by: Author): string {
  if (by.kind === "person") {
    return by.name;
  }
  return by.of === undefined ? "The agent" : `${by.of}'s agent`;
}

/** Returns what stands over what someone wrote: who wrote it, and whether they asked or answered. */
export function heading(entry: Words): string {
  const who = writer(entry.by);
  switch (entry.kind) {
    case "asked":
      return entry.to === undefined ? `${who} asked` : `${who} asked ${entry.to}`;
    case "answered":
      return `${who} answered`;
    case "comment":
      return who;
  }
}

/** An entry that one line says. */
export type Line = Exclude<Entry, Words>;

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
      return { kind: "act", says: `${entry.by} put it aside` };
  }
}

/** Returns whether what a person wrote reached the agent, and when; nothing of a question, nor of an agent's own words. */
export function reached(entry: Words, zone: string): string | undefined {
  if (entry.kind === "asked" || entry.by.kind === "agent") {
    return undefined;
  }
  return entry.reached === undefined
    ? "not yet reached"
    : `reached the agent at ${clock(entry.reached, zone)}`;
}
