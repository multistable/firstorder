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

export interface Saying {
  /**
   * Which case this is, from a set that may grow. The definition named `Saying.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `listening`: It listens at `address` and serves there, from this line until it answers. `beating`: Its engine beats, from this line until it answers, whether or not it holds the lease: a program that runs the engine alone, and so listens nowhere, says it once, as its first line, in the place of `listening`. `standing_by`: Another program's engine holds the lease, so this one's engine stands by, and takes up the work once that lease runs out. Said once each time the engine begins to stand by, and always after the program's first line, `listening` or `beating`. Taking the lease is not said: silence after this line does not mean that the engine still stands by.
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
