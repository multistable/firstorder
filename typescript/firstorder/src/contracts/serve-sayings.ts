// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/serve-sayings.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * An organisation, by its id: a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens. It holds no underscore, so that a text whose parts an underscore sets off can hold it.
 */
export type OrganisationId = string;

/**
 * A person's email address: a name, one `@` and a place, with no white space and no control character. The case of its letters is kept as it is written. The place needs no dot, so that `ada@localhost` is one.
 */
export type Email = string;

/**
 * A step of a card's walk, from the card's creation to the end of its turn and its close, in the order that `smoke` waits for them, from a set that may grow. A line of the log says each, and nothing else passes it. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `created`: The card was created. `begun`: The engine began the card's first turn. `claimed`: The pool that the command named claimed the turn's first attempt. `started`: That attempt was heard to run. `ended`: The turn ended completed, by that attempt, with nothing spent. `closed`: The command closed the card.
 */
export type Step = string;

/**
 * Each value of `Step` that its contract knows.
 */
export const STEP_VALUES = [
  "created",
  "begun",
  "claimed",
  "started",
  "ended",
  "closed",
] as const;

/**
 * A value of `Step` that its contract knows.
 */
export type KnownStep = (typeof STEP_VALUES)[number];

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * A step that a card's walk took: the line of the log that says it, and when that line was written.
 */
export interface Walked {
  /**
   * The step.
   */
  step: Step;
  /**
   * The number of the line that says it.
   */
  seq: Seq;
  /**
   * How many milliseconds after the card's creation the line was written, by the database's clock.
   */
  after_ms: number;
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * Where the person who runs `up` signs in from a browser, once. Whoever reads the address can sign in as them until it ends, so no other line or answer holds it.
 */
export interface OpenAt {
  /**
   * The address, for that person to open in a browser of this machine: the program's own page of signing in, with the code that signs them in after its `#`. It works once. No browser sends what follows a `#` to a server, so no server's log holds the code. The browser's own history may keep the address, which signs nobody in once it was used or its minute is over.
   */
  address: string;
  /**
   * When it works no more, by the database's clock: a minute after `up` made it.
   */
  ends: Time;
}

/**
 * An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
 */
export type Id = string;

/**
 * A runner (of a pool), by the id that it gives itself.
 */
export type RunnerId = string;

export interface Saying {
  /**
   * Which case this is, from a set that may grow. The definition named `Saying.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `listening`: It listens at `address` and serves there, from this line until it answers. `beating`: Its engine beats, from this line until it answers, whether or not it holds the lease: a program that runs the engine alone, and so listens nowhere, says it once, as its first line, in the place of `listening`. `standing_by`: Another program's engine holds the lease, so this one's engine stands by, and takes up the work once that lease runs out. Said once each time the engine begins to stand by, and always after the program's first line, `listening` or `beating`. Taking the lease is not said: silence after this line does not mean that the engine still stands by. `step`: `smoke` saw a step of its card's walk. Said once of each step, as its line comes, but for `closed` where the walk failed, whose answer says whether the card was closed. `opens`: `up` says where the person who runs it signs in from a browser. Said once, right after `listening`, and only where a terminal reads what it says: a pipe or a file is told nothing in its place, and a program that gives `up` a terminal of its own making is taken for the person who runs it. `registered`: `pool run` registered as its pool's active runner (of a pool), and the pool takes attempts by it from this line until it answers, or until another registers. Said once, as its one line. Another program that says it of the same pool took this one's place, and two that say it in turn are one pool that is installed twice.
   */
  said: string;
}

export interface SayingListening {
  /**
   * The address that it listens on, as a host and a port, in the form that `--listen` takes: the one that it was given, or the port that the system chose where it was given `0`; and, of `up`, which is given none, the port that the credentials file holds for its database, or one that the system chose where the file holds none or that one cannot be had.
   */
  address: string;
  /**
   * The organisation that `up` made, or found there with this person as its admin. Absent from `serve`'s line, which names none.
   */
  organisation?: OrganisationId;
  /**
   * That organisation's admin whom `up` serves: the user who ran it, by their address. Absent where the organisation is.
   */
  person?: Email;
}

export interface SayingBeating {}

export interface SayingStandingBy {}

export type SayingStep = Walked;

export type SayingOpens = OpenAt;

export interface SayingRegistered {
  /**
   * The organisation whose pool it is.
   */
  organisation: OrganisationId;
  /**
   * The pool, by its id.
   */
  pool: Id;
  /**
   * The namespace of its cluster in which each attempt is started.
   */
  namespace: string;
  /**
   * The id that it gave itself, drawn as it started, so that one that starts again is told from the one before.
   */
  runner: RunnerId;
}
