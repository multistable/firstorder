// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/ask-view.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What a command answers.
 */
export type Envelope = Answered | Refused;

/**
 * The answer of a command that did what was asked.
 */
export interface Answered {
  /**
   * Always true: the command did what was asked.
   */
  ok: true;
  /**
   * The command that ran.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it took none.
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * What it answers.
   */
  result: AskView;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * An ask on a card: whom it is for, as it was put, and where it stands: open, or settled, with how, by whom, when and in what words, where any were said. Where it is private, and the reader neither asked it, nor is whom it is for, nor holds `private.read` on the card's board, it stands without what it asks and without what was said to it: the ask as it was put, the option and the words that answered it, and the reason that it was withdrawn for.
 */
export interface AskView {
  /**
   * Its id.
   */
  ask: AskId;
  /**
   * Whom it is for.
   */
  to: Addressee;
  /**
   * Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
   */
  private: boolean;
  /**
   * The ask, as it was put. Absent where it is private, and the reader neither asked it, nor is whom it is for, nor holds `private.read` on the card's board.
   */
  put?: AskPut;
  /**
   * Whether its question, or the key or the text of an option of it, holds hidden text. Absent where none does, where the ask as it was put is left out, and from the answer of an earlier program, which did not say.
   */
  put_hides?: boolean;
  /**
   * Who asked.
   */
  asker: ActorId;
  /**
   * When it reached its addressee. Absent until then.
   */
  shown?: Time;
  /**
   * How it was settled. Absent while it is open.
   */
  settled?: Settling;
  /**
   * Who settled it: who answered it, who did what it asked for, or who withdrew it. Absent while it is open, and from the answer of an earlier program, which did not say.
   */
  settled_by?: ActorId;
  /**
   * When it was settled. Absent while it is open, and from the answer of an earlier program, which did not say.
   */
  settled_at?: Time;
  /**
   * The option that answered it. Absent where words alone, or the act that it asked for, answered it, it is not answered, or the ask as it was put is absent.
   */
  option?: OptionKey;
  /**
   * The words that answered it. Absent where an option alone, or the act that it asked for, answered it, it is not answered, or the ask as it was put is absent, and from the answer of an earlier program, which did not say.
   */
  words?: string;
  /**
   * Why it was withdrawn, in words. Absent where it is not withdrawn, or the ask as it was put is absent, and from the answer of an earlier program, which did not say.
   */
  reason?: string;
  /**
   * Whether what was said as it was settled, the words that answered it or the reason that it was withdrawn for, holds hidden text. Absent where it holds none, where neither is there, and from the answer of an earlier program, which did not say.
   */
  settled_hides?: boolean;
}

/**
 * An ask's id.
 */
export type AskId = string;

/**
 * Whom words or an ask are for: who, never where, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `everyone`: Everyone on the card. `reporter`: The card's reporter. `engineer`: The card's engineer. `duplicate_reporters`: The reporters of the cards closed as duplicates of this one.
 */
export type Addressee = string;

/**
 * Each value of `Addressee` that its contract knows.
 */
export const ADDRESSEE_VALUES = [
  "everyone",
  "reporter",
  "engineer",
  "duplicate_reporters",
] as const;

/**
 * A value of `Addressee` that its contract knows.
 */
export type KnownAddressee = (typeof ADDRESSEE_VALUES)[number];

/**
 * The payload of `ask.put`.
 */
export interface AskPut {
  /**
   * The ask's id.
   */
  ask: AskId;
  /**
   * What sort of question it is.
   */
  kind: AskKind;
  /**
   * Whom it is for.
   */
  to: Addressee;
  /**
   * Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
   */
  private: boolean;
  /**
   * Whom its words were meant for, where they are held: the words of an agent that may have read private data, kept private for the card's engineer. Absent where they are not held.
   */
  held_for?: HeldFor;
  /**
   * The question, in words.
   */
  question: string;
  /**
   * The answers that it offers. Empty where words answer it.
   */
  options: AskOption[];
  /**
   * The option that the asker recommends. Absent where it recommends none.
   */
  recommend?: OptionKey;
  /**
   * The option that it takes when no one answers in time. Absent where it waits for an answer.
   */
  default?: AskDefault;
  /**
   * Whether what its answer decides can be undone.
   */
  reversible: boolean;
  /**
   * Whether the card waits on it.
   */
  blocking: boolean;
  /**
   * What the agent needs, which made it ask.
   */
  need: Need;
}

/**
 * What sort of question an ask is, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `question`: A plain question, which words answer. `acceptance`: Whether to accept a card's brief. `signoff`: Whether to sign a card's work off. `trial`: Whether what a person tried out does what they asked. `held`: Whether to pass on an agent's words, a comment that is held for the card's engineer: its question is that comment's words, and its id the comment's id. The board alone puts one, with the comment, and no answer settles it: the first comment that passes the words on does, and so does its withdrawal, with the reason that they are not passed on.
 */
export type AskKind = string;

/**
 * Each value of `AskKind` that its contract knows.
 */
export const ASK_KIND_VALUES = [
  "question",
  "acceptance",
  "signoff",
  "trial",
  "held",
] as const;

/**
 * A value of `AskKind` that its contract knows.
 */
export type KnownAskKind = (typeof ASK_KIND_VALUES)[number];

/**
 * Whom an agent meant held words for. They are kept private, for the card's engineer, because the agent may have read private data as it wrote them; this is what the agent asked for.
 */
export interface HeldFor {
  /**
   * Whom the agent meant the words for.
   */
  to: Addressee;
  /**
   * Whether the agent sent them as private.
   */
  private: boolean;
}

/**
 * One answer that an ask offers.
 */
export interface AskOption {
  /**
   * The option's key, which an answer names.
   */
  key: OptionKey;
  /**
   * What the option says.
   */
  text: string;
}

/**
 * The key of one option of an ask, which an answer names.
 */
export type OptionKey = string;

/**
 * The option that an ask takes when no one answers it in time.
 */
export interface AskDefault {
  /**
   * The option taken.
   */
  option: OptionKey;
  /**
   * How long after the ask was shown it is taken, in whole seconds: the unit is in the name, so that no caller sends minutes.
   */
  after_seconds: Seconds;
}

/**
 * A wait, in whole seconds, from 1.
 */
export type Seconds = number;

/**
 * What an agent needs of a person, which makes it ask, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `product_decision`: Business, scope or behaviour that only a person may decide. `missing_context`: A fact that only a person knows or can reach. `missing_access`: The agent cannot act or check: it lacks a place, an account or a right. `friction`: The program's own tools got in the agent's way. `governance`: A rule asks for a person: a sign-off, an approval or a decision that someone must own. `findable`: The agent could have found the answer itself, and chose to confirm it.
 */
export type Need = string;

/**
 * Each value of `Need` that its contract knows.
 */
export const NEED_VALUES = [
  "product_decision",
  "missing_context",
  "missing_access",
  "friction",
  "governance",
  "findable",
] as const;

/**
 * A value of `Need` that its contract knows.
 */
export type KnownNeed = (typeof NEED_VALUES)[number];

/**
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * How an ask was settled, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `answered`: Answered, by an option, words or both, or, of an ask of an acceptance or of a sign-off, by the act that it asked for, which gives neither. `withdrawn`: Withdrawn, by who asked or by an engineer.
 */
export type Settling = string;

/**
 * Each value of `Settling` that its contract knows.
 */
export const SETTLING_VALUES = [
  "answered",
  "withdrawn",
] as const;

/**
 * A value of `Settling` that its contract knows.
 */
export type KnownSettling = (typeof SETTLING_VALUES)[number];

/**
 * A command that can be run next.
 */
export interface NextAction {
  /**
   * The command line. It runs as written or, with `params`, once each placeholder is filled.
   */
  command: string;
  /**
   * What running it does, in one sentence.
   */
  description: string;
  /**
   * What each placeholder of the command takes, by its name.
   */
  params?: {
    [k: string]: Param;
  };
}

/**
 * What one placeholder of a command takes.
 */
export interface Param {
  /**
   * The value to give, known from this answer.
   */
  value?: Scalar;
  /**
   * What leaving it out means.
   */
  default?: Scalar;
  /**
   * The only values that it takes.
   */
  enum?: string[];
  /**
   * What it means in the command.
   */
  description?: string;
}

/**
 * A value that is written as one word of a command line.
 */
export type Scalar = number | string;

/**
 * The answer of a command that did not do what was asked.
 */
export interface Refused {
  /**
   * Always false: the command did not do what was asked.
   */
  ok: false;
  /**
   * The command that was asked for, as far as it was understood.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it never ran.
   */
  args?: {
    [k: string]: unknown;
  };
  error: Refusal;
  /**
   * What to do about it. It never says the message again.
   */
  fix?: string;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}
