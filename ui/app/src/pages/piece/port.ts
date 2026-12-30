// SPDX-License-Identifier: Apache-2.0
// The port of a piece's page: the facts that the page draws, and the acts that it takes. The data of
// the signed boards stand behind it for the check, and the TypeScript client's calls for the app. A
// fact is a value, and the page finds the words for it, in `words.ts` or in the part that draws it. What a
// person or an agent wrote is passed as it was written.
import type { Within } from "firstorder-kit/frame";

import type { Done, FramePort } from "../../shell/port.ts";

/** The page's port. New facts are a new port. */
export interface PiecePort extends FramePort {
  readonly piece: Piece;
  readonly acts: Acts;
}

/** What the page says of a piece. */
export interface Piece {
  readonly key: string;
  readonly title: string;
  /** What holds it: its project, then its plan where it has one. */
  readonly within: readonly Within[];
  readonly brief: Brief;
  /** The names of the two people that answer for it, where it has them. */
  readonly owner: string | undefined;
  readonly engineer: string | undefined;
  /** What it has spent and what it may spend, in whole dollars. */
  readonly spend: number;
  readonly limit: number;
  readonly standing: Standing;
  /** What happened, the oldest first. */
  readonly activity: readonly Entry[];
  /** Whether more happened before the first of `activity`. */
  readonly earlier: boolean;
  /** Whether its work can be read as a trace. The control of Activity and Trace stands only then. */
  readonly traced: boolean;
  readonly checks: readonly Check[];
}

/** A brief: its first paragraph, and each that follows. */
export interface Brief {
  readonly opens: string;
  readonly rest: readonly string[];
}

/** A person: their name, and whether they are the one who reads the page, which their name does not tell. */
export interface Person {
  readonly name: string;
  readonly you: boolean;
}

/** Where a piece stands, with what the page says of that. Each has a signed board. */
export type Standing =
  /** The reader was asked something, and the piece rests on their answer. */
  | {
      readonly kind: "question";
      readonly asked: string;
      readonly question: string;
      readonly options: readonly Option[];
    }
  /** It waits for its work to begin. */
  | { readonly kind: "waiting" }
  /** Its brief waits for the reader to accept it, for the reason given. */
  | { readonly kind: "brief"; readonly asked: string; readonly why: string }
  | { readonly kind: "paused"; readonly by: Person; readonly at: string }
  /** The reader took it over. */
  | { readonly kind: "taken-over" }
  /** The platform stopped it, for the reason given, and it waits for the reader's word. */
  | { readonly kind: "quarantined"; readonly at: string; readonly why: string }
  /** It closed with an answer, which rests on the evidence. */
  | {
      readonly kind: "answered";
      readonly at: string;
      readonly answer: string;
      readonly evidence: readonly string[];
    };

/** An answer that a question offers. */
export interface Option {
  readonly option: string;
  readonly says: string;
  /** Whether whoever asked recommends it. */
  readonly recommended: boolean;
}

/** Who wrote words: a person, by their name, or an agent, which is the piece's own but where it is `of` a person, on whose laptop it ran. */
export type Author =
  | { readonly kind: "person"; readonly name: string }
  | { readonly kind: "agent"; readonly of?: string };

/** One thing that happened to a piece. An instant is as the server writes one. */
export type Entry =
  /** An agent's note on its own work. */
  | { readonly kind: "note"; readonly at: string; readonly says: string }
  | { readonly kind: "created"; readonly at: string; readonly by: string }
  /** No agent has started it yet. */
  | { readonly kind: "unstarted" }
  | { readonly kind: "paused"; readonly at: string; readonly by: string }
  | { readonly kind: "taken-over"; readonly at: string; readonly by: string }
  /** Where the agent's last work is saved. */
  | { readonly kind: "saved"; readonly branch: string }
  | { readonly kind: "quarantined"; readonly at: string }
  /** Someone asked something, of a person where it was for one alone. */
  | {
      readonly kind: "asked";
      readonly at: string;
      readonly by: Author;
      readonly to: string | undefined;
      readonly says: string;
    }
  | ({ readonly kind: "answered" } & Written)
  | ({ readonly kind: "comment" } & Written);

/** What someone wrote to a piece, and when a person's words reached its agent, where they have. */
interface Written {
  readonly at: string;
  readonly by: Author;
  readonly says: string;
  readonly reached?: string;
}

/** A check that the piece must pass, and the word for where it stands, as `passed`: the server's, from a set that may grow. */
export interface Check {
  readonly check: string;
  readonly stands: string;
}

/** What the page may do: each is one call, and gives the server's refusal where there is one. */
export interface Acts {
  /** Answers the question by one of its options. */
  readonly answer: (option: string) => Done;
  /** Accepts the brief as it stands. */
  readonly accept: () => Done;
  /** Asks for the brief to be changed, in the reader's words. */
  readonly askForChanges: (words: string) => Done;
  readonly pause: () => Done;
  readonly resume: () => Done;
  readonly takeOver: () => Done;
  readonly handBack: () => Done;
  /** Lets a piece that the platform stopped go on. */
  readonly clear: () => Done;
  /** Starts its work again, which cannot be undone. The page offers it only where it is given, and does not call it yet: no signed board draws the step that is to come before. */
  readonly restart?: () => Done;
  /** Closes it, saying why where the words are not empty. One that waits for a yes is told no, which the server refuses without a reason. */
  readonly close: (why: string) => Done;
  /** Opens it again, for the reason given. */
  readonly reopen: (why: string) => Done;
  /** Writes a comment on it. */
  readonly comment: (words: string) => Done;
}
