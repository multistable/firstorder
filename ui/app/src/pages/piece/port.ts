// SPDX-License-Identifier: Apache-2.0
// The port of a piece's page: the facts that the page draws, and the acts that it takes. The data of
// the signed boards stand behind it for the check, and the TypeScript client's calls for the app. A
// fact is a value, and the page finds the words for it, in `words.ts` or in the part that draws it. What a
// person or an agent wrote is passed as it was written.
import type { Within } from "firstorder-kit/frame";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import type { Done, FramePort, Option } from "../../shell/port.ts";

/** The page's port, once its piece was read. New facts are a new port. */
export interface PiecePort extends FramePort {
  readonly piece: Piece;
  readonly may: May;
  /** What the page may do. An act that is absent has no press on the page, and no empty place where one would stand. */
  readonly acts: Partial<Acts>;
  /** The ids of the comments on the piece, where they are known. By its own the page tells that a comment was written whose answer was lost. */
  readonly comments?: readonly string[];
  /** What the piece is owed still, where that is known, by the places where the page takes it: `head` for the yes of one that is open and has none, and `ask` with the id of each open ask, whether the page draws that now or not. Until then what became of an act that was to give it stays said, where no answer came to that. */
  readonly owed?: readonly string[];
}

/** The page's port where it has no piece to draw: it was not read yet, or the server refused it, as one that is not there. */
export interface NoPiece extends FramePort {
  readonly piece?: never;
  readonly refused?: RefusalDrawn;
}

/** What the reader may do on the piece, by their role, and by what is asked of them. An act that they may not take is drawn in its place, off, and says why (DS-KIT-002). */
export interface May {
  /** The name of their role, or nothing where no grant gives them one. */
  readonly role?: string | undefined;
  /** Whether they may take each act that the port gives. One that it says nothing of they may not. */
  readonly holds: Readonly<Partial<Record<keyof Acts, boolean>>>;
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
  /** Its money, where that is known. */
  readonly money?: Money;
  readonly standing: Standing;
  /** What it asks of the reader, where it does, wherever it stands. */
  readonly asks?: Asking | undefined;
  /** The ask that the page was opened at, by its address, where it waits for the reader still: it is drawn in the place of any other. */
  readonly opened?: Asking | undefined;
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

/** What a piece has spent and what it may spend, in whole dollars. */
export interface Money {
  readonly spend: number;
  readonly limit: number;
}

/** A person: their name, and whether they are the one who reads the page, which their name does not tell. */
export interface Person {
  readonly name: string;
  readonly you: boolean;
}

/** How much of the checklist that an agent keeps of its work is done: how many of its steps, of all. */
export interface Checklist {
  readonly done: number;
  readonly all: number;
}

/** What an agent does now, in its own words, which a report may have cut, and since when it does it: never when a report last said so. */
export interface Doing {
  readonly says: string;
  readonly since: string;
}

/** What is told of an agent that runs. */
interface Runs {
  /** When its turn began. An agent's note from before it is of an earlier turn. */
  readonly began: string;
  /** When its turn host last reported, by the server's clock, where a report came. A pool that is heard of says nothing of the agent, and is no report. */
  readonly heard: string | undefined;
  /** When the server gave the answer that `heard` came in, by the same clock. The lamp is judged by this instant alone: the frame's `now` may be later, and of another clock. */
  readonly asOf: string;
  /** What it does, where it said that. */
  readonly does: Doing | undefined;
}

/**
 * How the turn of an agent at work stands, as the server was told of it. A signed board draws one that
 * runs, is heard and says what it does; every other is drawn by none yet, and the page says it in a
 * sentence of the same form.
 */
export type Turn =
  /** A pool took it, and its agent is not heard to run yet. */
  | { readonly stands: "claimed"; readonly at: string }
  /** Its agent runs. Of an attempt whose claim lapsed while its turn goes on, whoever fills the port gives the last instant at which it was heard of before it was asked to go, and none of its later reports. */
  | ({ readonly stands: "running"; readonly heard: string } & Runs)
  /** It was asked to stop. An agent that runs goes on until it does; one that was not heard to run yet has no `heard`. */
  | ({ readonly stands: "stopping"; readonly at: string } & Runs)
  /** What ran it was lost, and it waits for another try. */
  | { readonly stands: "lost"; readonly at: string };

/** Whose an ask is to answer: a person's, or everyone's. */
export type Whose = Person | "everyone";

/** What the page has of every ask: its id, when it was put, and, of one that its reader may not answer, `whose` it is. The answers of that one are off, and it says so (DS-ATTN-001). Of one that is theirs alone, and that their role does not hold, it says nothing. */
interface Put {
  readonly ask: string;
  readonly asked: string;
  readonly whose?: Whose;
}

/** What a piece asks of its reader. */
export type Asking =
  /** Their answer, which is one of the options. */
  | ({
      readonly kind: "question";
      readonly question: string;
      readonly options: readonly Option[];
    } & Put)
  /** Their yes to its brief, for the reason given. */
  | ({ readonly kind: "brief"; readonly why: string } & Put);

/** That somebody paused a piece, and when. */
export interface Pause {
  readonly by: Person;
  readonly at: string;
}

/** Where a piece stands, with what the page says of that. Each has a signed board, at work by one way of its turn alone, but for one that is `said`. */
export type Standing =
  /** An agent is at work on it, as its turn stands. */
  | {
      readonly kind: "working";
      readonly turn: Turn;
      /** Where its agent keeps one. */
      readonly checklist: Checklist | undefined;
    }
  /** As the server says it, in its own sentence: that of a piece which stands as no signed board draws. In none where the server gives none, and where the sentence is about the very ask that the page draws, whose signed boards have nothing beside it. It is `quiet` where no comment brings an agent to it, as while it waits for a sign-off or to land, once it was put to a person, and once it is closed. */
  | { readonly kind: "said"; readonly says: string | undefined; readonly quiet?: true }
  /** A tag keeps agents off it, as its id says: who put it on last, and when. */
  | { readonly kind: "held"; readonly tag: string; readonly by: Person; readonly at: string }
  /** It waits for its work to begin. */
  | { readonly kind: "waiting" }
  /** It was paused, by one person, and by each of the `also` after them while it stood so: a line of the page says each. */
  | ({ readonly kind: "paused"; readonly also?: readonly Pause[] } & Pause)
  /** The reader took it over. */
  | { readonly kind: "taken-over" }
  /** It closed with an answer, which rests on the evidence. */
  | {
      readonly kind: "answered";
      readonly at: string;
      readonly answer: string;
      readonly evidence: readonly string[];
    };

/** Who wrote words: a person, by their name, or by their `part` in the piece where nobody gave one; or an agent, which is the piece's own but where it is `of` a person, on whose laptop it ran. */
export type Author =
  | { readonly kind: "person" | "part"; readonly name: string }
  | { readonly kind: "agent"; readonly of?: string };

/** One thing that happened to a piece. An instant is as the server writes one. */
export type Entry =
  /** An agent's note on its own work: the piece's own agent's, but where it is `of` a person, on whose laptop the agent ran. */
  | {
      readonly kind: "note";
      readonly at: string;
      readonly says: string;
      readonly of?: string;
    }
  | { readonly kind: "created"; readonly at: string; readonly by: string }
  /** No agent works on it yet, and why, in one sentence. */
  | { readonly kind: "unstarted"; readonly says: string }
  | { readonly kind: "paused"; readonly at: string; readonly by: string }
  | { readonly kind: "taken-over"; readonly at: string; readonly by: string }
  /** Where the agent's last work is saved. */
  | { readonly kind: "saved"; readonly branch: string }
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

/** What someone wrote to a piece. */
interface Written {
  readonly at: string;
  readonly by: Author;
  readonly says: string;
  /** When a person's words reached its agent, or `false` where they have not yet. Absent where that is not known, and the page says nothing of it then. */
  readonly reached?: string | false;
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
  /** Accepts the brief, as its reader was first shown it: in the ask for that yes, or in the head, where nobody asks for it and the piece has none. */
  readonly accept: () => Done;
  /** Asks for the brief to be changed, in the reader's words. */
  readonly askForChanges: (words: string) => Done;
  readonly pause: () => Done;
  readonly resume: () => Done;
  readonly takeOver: () => Done;
  readonly handBack: () => Done;
  /** Starts its work again, which cannot be undone. The page offers it only where it is given, and does not call it yet: no signed board draws the step that is to come before. */
  readonly restart?: () => Done;
  /** Closes it, saying why where the words are not empty. It is not given of one that waits for a yes, which ends by a no. */
  readonly close: (why: string) => Done;
  /** Opens it again, for the reason given, which the server asks for. The page offers it only where it is given, and does not call it yet: no signed board draws where the reason is written. */
  readonly reopen?: (why: string) => Done;
  /** Writes a comment on it. */
  readonly comment: (words: string) => Done;
}
