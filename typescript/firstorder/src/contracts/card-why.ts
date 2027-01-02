// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/card-why.json`, and never by hand, by:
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
  result: CardWhy;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * Why a card waits, or that it waits for nothing: what holds of it, whom it waits on, and since when. It names no person, no pool and no board, so that whoever may read the card may read all of it, but for what its turn does, which is left out where the turn's words are held and its reader is not shown them.
 */
export interface CardWhy {
  /**
   * Which part of a card's way it is in. Absent on a closed card, and where a newer program wrote the role of its column.
   */
  station?: Station;
  /**
   * What holds of the card.
   */
  code: StateCode;
  /**
   * The same, as one sentence or two for a person, with no time in it.
   */
  says: string;
  /**
   * Whom the card waits on, by their role alone. Absent where the code is `closed`, of a card that waits on nobody.
   */
  waits_on?: WaitsOn;
  /**
   * What in the policy decides it. Absent where the policy decides nothing of it.
   */
  policy?: PolicyRow;
  /**
   * Since when it holds.
   */
  since: Since;
  /**
   * The time of all that is told here, by the server's clock. Absent from the answer of an earlier program, which did not say.
   */
  now?: Time;
  /**
   * How many lines of the log are about the card at that time. Absent from the answer of an earlier program, which did not say.
   */
  revision?: number;
  /**
   * What is told of the attempt that the card's turn runs as. Absent where no turn runs, where its attempt is gone, and from the answer of an earlier program, which did not say.
   */
  attempt?: AttemptTold;
}

/**
 * Which part of a card's way it is in, from a set that may grow: the kind of its agent while one has it, else what its column's role says. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `intake`: It came in, and is looked at before its yes. `queue`: It has its yes, and waits for its work to start. `build`: It is being built. `investigate`: It is being investigated. `verify`: Its work is done, and is being verified. `land`: Its work is landing.
 */
export type Station = string;

/**
 * Each value of `Station` that its contract knows.
 */
export const STATION_VALUES = [
  "intake",
  "queue",
  "build",
  "investigate",
  "verify",
  "land",
] as const;

/**
 * A value of `Station` that its contract knows.
 */
export type KnownStation = (typeof STATION_VALUES)[number];

/**
 * What holds of a card, from a set that may grow: one code for each state (of a card). A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `calling`: It owes a turn now, and nothing holds the turn back. `gathering`: Its news gathers before a turn begins for it. `nowhere_to_run`: It owes a turn, or its turn's next attempt, and its organisation has no pool. `last_not_gone`: It owes a turn, and an attempt of an earlier one is not known to be gone. `in_line`: Its turn is offered, and no pool has claimed it. `offline`: No runner (of a pool) calls for the pool that its turn is offered to, or that claimed an attempt of the card which is not known to be gone, and which nobody has just heard of. `no_room`: Its turn is offered to a pool that has no slot of its kind. `at_work`: A pool claimed its turn, and what runs it is heard of. `another_called`: An attempt of its turn was lost, and the next is not offered yet. `gone_quiet`: Its attempt was not heard of for as long as a claim lasts, and is not known to be gone. `stopping`: Its turn, or the attempt of its turn, has to stop, and has not ended. `taken`: A person holds it. `paused`: The tag `paused` holds its turns. `held_by_tag`: Another tag of the policy holds its turns, and `paused` does not. `organisation_paused`: It owes a turn, which the pause of its organisation keeps back. `decline_untold`: It was declined, and its reporter was not told yet. `awaits_yes`: It was looked at, stands short of the gate and carries no yes, which an engineer gives it. `nobody_accepts`: It waits for a yes, and a tag of the policy says that nobody gives it one. `has_its_yes`: It has its yes and stands short of the gate, and nothing new was said since it was looked at: an engineer moves it on. `no_yes`: It is past the gate, and carries no yes. `put_to_a_person`: It was put to a person, and its last turn gives its next no kind. `answer_held`: An investigation answered what its build asked, and the answer is held for its engineer. `asked`: An ask on it is open. `handed_on`: The program handed it on, and nothing new was said since. `nothing_new`: Its last turn did its work, and nothing new was said since. `awaits_signoff`: It awaits a person's sign-off. `landing`: Its work waits to land. `late`: The program fails at it, again and again. `stood_still`: No engine has the lease (of the engine), so that no card of any organisation moves. `next_step_owed`: It owes a step that begins no turn and stops none: its turn's end, its hand-on or a move of the platform's. `closed`: It is closed.
 */
export type StateCode = string;

/**
 * Each value of `StateCode` that its contract knows.
 */
export const STATE_CODE_VALUES = [
  "calling",
  "gathering",
  "nowhere_to_run",
  "last_not_gone",
  "in_line",
  "offline",
  "no_room",
  "at_work",
  "another_called",
  "gone_quiet",
  "stopping",
  "taken",
  "paused",
  "held_by_tag",
  "organisation_paused",
  "decline_untold",
  "awaits_yes",
  "nobody_accepts",
  "has_its_yes",
  "no_yes",
  "put_to_a_person",
  "answer_held",
  "asked",
  "handed_on",
  "nothing_new",
  "awaits_signoff",
  "landing",
  "late",
  "stood_still",
  "next_step_owed",
  "closed",
] as const;

/**
 * A value of `StateCode` that its contract knows.
 */
export type KnownStateCode = (typeof STATE_CODE_VALUES)[number];

/**
 * Whom a card waits on, from a set that may grow: a role, and never a person's name. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `program`: The program itself, and no person. `admin`: An admin of the organisation. `engineer`: An engineer. `reporter`: Whoever asked for the card. `anyone`: Anyone on the card.
 */
export type WaitsOn = string;

/**
 * Each value of `WaitsOn` that its contract knows.
 */
export const WAITS_ON_VALUES = [
  "program",
  "admin",
  "engineer",
  "reporter",
  "anyone",
] as const;

/**
 * A value of `WaitsOn` that its contract knows.
 */
export type KnownWaitsOn = (typeof WAITS_ON_VALUES)[number];

/**
 * What in the policy in force decides why a card waits.
 */
export interface PolicyRow {
  /**
   * The id of the tag, or the name of the type of card, that decides it, as the code says which.
   */
  key: string;
  /**
   * The number of the policy that says so.
   */
  number: PolicyNumber;
}

/**
 * The number of a policy that the install took, from 1. A policy with a greater number was taken later.
 */
export type PolicyNumber = number;

/**
 * Since when what holds of a card does.
 */
export interface Since {
  /**
   * The time.
   */
  at: Time;
  /**
   * The `seq` of the line (of the log) that says it, which its reader may not be one to read. Absent where no line does, as of a time that the program alone keeps.
   */
  line?: Seq;
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * What is told of the attempt that a card's turn runs as. It names no pool and nothing that runs there, and says nothing of what the attempt spends.
 */
export interface AttemptTold {
  /**
   * The number of the turn, among the card's.
   */
  turn: TurnNumber;
  /**
   * The number of the attempt, among the turn's.
   */
  attempt: AttemptNumber;
  /**
   * Where it is.
   */
  is: AttemptIs;
  /**
   * When its turn host last reported. Absent until it has, and where the attempt was asked to go before it had.
   */
  reported_at?: Time;
  /**
   * When it is silent, unless a report comes before then: from that time on, nothing says that it still runs. Absent where `reported_at` is.
   */
  silent_at?: Time;
  /**
   * What its turn does. Absent where no report has said it, and where the turn's words are held and the reader is not shown them: the answer says nothing of that.
   */
  doing?: DoingTold;
}

/**
 * The number of a turn on its card, from 1. A turn with a greater number began later.
 */
export type TurnNumber = number;

/**
 * The number of an attempt at its turn, from 1. Each attempt after the first has the number after the one before it.
 */
export type AttemptNumber = number;

/**
 * Where an attempt that is not gone is, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `offered`: It is offered to a pool, and none has claimed it. `claimed`: A pool claimed it, and it has not been heard to run. `started`: It was heard to run. `leaving`: It was asked to go, and is not known to be gone.
 */
export type AttemptIs = string;

/**
 * Each value of `AttemptIs` that its contract knows.
 */
export const ATTEMPT_IS_VALUES = [
  "offered",
  "claimed",
  "started",
  "leaving",
] as const;

/**
 * A value of `AttemptIs` that its contract knows.
 */
export type KnownAttemptIs = (typeof ATTEMPT_IS_VALUES)[number];

/**
 * What a turn does, as its reports say it.
 */
export interface DoingTold {
  /**
   * What the last report that says it says: the agent's own words, which nobody has checked.
   */
  says: string;
  /**
   * Whether those words hold hidden text. Absent where they hold none.
   */
  says_hides?: boolean;
  /**
   * Since when its reports say it in the same words.
   */
  since: Time;
}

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
