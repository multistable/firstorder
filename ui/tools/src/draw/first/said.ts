// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). What the parts of the first release say in
// words: a run of facts, a person by their name, the column that a role folds into, and a piece's one
// line of state.
import { PEOPLE } from "../content.ts";
import { mark, type Role } from "../marks.ts";
import { type Piece } from "../parts.ts";

/** Muted ink, for the quiet words of a screen; the scaffold's own `note` is a caption beside a drawing, so the colour is said here. */
export const QUIET = 'style="color:var(--ink-muted)"';

/** A separator held to the words on both sides, for a line that the kit cuts and that holds no run of facts. */
export const HELD = "\u00A0·\u00A0";

/**
 * Returns a run of facts, which breaks between its facts and never opens a line with its separator:
 * each fact carries the separator before it, and the run is set back by a separator's width inside a
 * box that clips (`[data-facts]`).
 */
export function facts(said: readonly string[], link = false): string {
  if (said.length < 2) {
    return said.join("");
  }
  // a run that holds a link keeps room under its line for the link's underline, which the clipping box would cut
  return `<span data-facts${link ? ' style="padding-bottom: var(--space-4)"' : ""}><span>${said.map((one) => `<span><span data-sep aria-hidden="true">·</span><span>${one}</span></span>`).join("")}</span></span>`;
}

// ── A project's board ─────────────────────────────────────────────────────────────────────────

/** The board's four columns, by the screens' names, in their order; done and dropped are no column. */
export const FOUR = {
  waiting: "Waiting",
  working: "Working",
  needs: "Needs a person",
  landing: "Landing",
} as const;

/** One of the board's four columns. */
export type Four = keyof typeof FOUR;

/** Which of the four columns a role folds into; none for a closed piece. */
const FOLD: Readonly<Record<Role, Four | null>> = {
  intake: "waiting",
  "waiting to start": "waiting",
  working: "working",
  "waiting for a yes": "needs",
  "needs a person": "needs",
  "awaiting sign-off": "needs",
  landing: "landing",
  done: null,
  dropped: null,
};

/** Returns the column a piece stands in, by its role. */
export function fourOf(role: Role): Four | null {
  return FOLD[role];
}

/** Returns a person's name, from their initials (`PEOPLE`). */
export function nameOf(initials: string): string {
  return Object.entries(PEOPLE).find(([held]) => held === initials)?.[1] ?? initials;
}

/** Returns whom a piece waits on: the person its wait names, else, in Needs a person, its engineer. */
function waitsOn(piece: Piece): string | undefined {
  const said = /waits on ([A-Z]{2})/u.exec(piece.alsoPerson ?? piece.wait ?? "")?.[1];
  if (said !== undefined) {
    return said;
  }
  return fourOf(piece.role) === "needs" ? piece.who.person : undefined;
}

/** What a person's word is wanted for, in Needs a person. */
function needed(piece: Piece): string {
  if (piece.role === "awaiting sign-off") {
    return "sign-off";
  }
  return piece.role === "waiting for a yes" ? "yes" : "answer";
}

/** A piece's one line of state: its mark, its words, whether they are a live line, and whether it waits on the reader. */
export interface Said {
  readonly mark: string;
  readonly words: readonly string[];
  readonly live: boolean;
  readonly mine: boolean;
}

/** Returns the agent's newest note, its own words: a live line's words after its kind ("build · writing the tests" says "writing the tests"). */
function noteOf(live: string): string {
  const at = live.indexOf(" · ");
  return at < 0 ? live : live.slice(at + 3);
}

/**
 * Returns a piece's one line of state: on the board the words below
 * its column's name alone, in a table its column's word first. In Needs a person, whose word it waits
 * for ("your sign-off", "Jo Tan's yes"); in Landing, "checks running" where a check runs; in Working, its
 * tag, the agent's newest note, or who took it over; nothing for a piece that only waits. Its mark:
 * the amber diamond where it waits on a person, whatever its role, the half-lit lamp where an agent is
 * at work, and none else.
 */
export function saidOf(piece: Piece, viewer: string, onBoard: boolean): Said {
  const column = fourOf(piece.role);
  const on = waitsOn(piece);
  const words: string[] = onBoard || column === null ? [] : [FOUR[column]];
  if (column === "needs") {
    words.push(`${on === viewer ? "your" : `${nameOf(on ?? "")}'s`} ${needed(piece)}`);
  } else if (column === "landing") {
    if (piece.wait === "a check") {
      words.push("checks running");
    }
  } else if (column === "working") {
    if (piece.tag !== undefined) {
      words.push(piece.tag);
    }
    if (piece.live !== undefined) {
      words.push(noteOf(piece.live));
    }
    if (piece.who.agent === undefined) {
      words.push(
        piece.who.person === viewer
          ? "taken over by you"
          : `taken over by ${nameOf(piece.who.person)}`,
      );
    }
  }
  const shape =
    on === undefined
      ? piece.live === undefined
        ? ""
        : mark("half-lit", "running")
      : mark("diamond", "person");
  return {
    mark: shape,
    words,
    live: piece.live !== undefined && on === undefined,
    mine: column === "needs" && on === viewer,
  };
}

/** Returns a piece's age, its clock's duration alone ("6 min, stopped" is "6 min"). */
export function ageOf(piece: Piece): string {
  return (piece.clock ?? "").split(",")[0] ?? "";
}
