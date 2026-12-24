// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/serve-sayings.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

export interface Saying {
  /**
   * Which case this is, from a set that may grow. The definition named `Saying.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `listening`: It listens at `address` and serves there, from this line until it answers. `standing_by`: Another program's engine holds the lease, so this one's engine stands by: the program serves, and its engine takes up the work once that lease runs out. Said once each time the engine begins to stand by, and always after `listening`. Taking the lease is not said: silence after this line does not mean that the engine still stands by.
   */
  said: string;
}

export interface SayingListening {
  /**
   * The address that it listens on, as a host and a port, in the form that `--listen` takes: the one that it was given, or the port that the system chose where it was given `0`.
   */
  address: string;
}

export interface SayingStandingBy {}
