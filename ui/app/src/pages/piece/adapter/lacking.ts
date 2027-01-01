// SPDX-License-Identifier: Apache-2.0
// What the piece's page draws or does and its adapter does not get from the server yet: most of it the
// server answers in no way that the TypeScript client has, and where it does, the field says which call
// gives it. While this holds anything the page is not built for a reader and no link leads to it: the app
// has no value of this type to give the adapter. A field goes with the change by which the adapter asks for it.
//
// Restart and the trace are not among them, since the page stands without either: the adapter gives no
// `restart`, and says that the work is not traced, so that the page draws neither.
//
// An agent at work is not among them either: signed boards draw it and the page does too, but the adapter
// gives no port for it, since no endpoint shows a person anything that a turn host's report keeps. What
// each fact of it lacks, and what the server keeps in its place:
//
// - how its turn stands: no answer says it. The lines of the feed say what it can be told from: that a turn
//   started, and when, that an attempt of it was claimed, was heard to run or was lost, and that the turn
//   was asked to stop, or ended.
// - when its turn host last reported: nothing keeps that alone. `heard_at`, on the attempt's row, looks
//   like it and is not: each claim of the attempt's pool that lists it moves it too, so that a lamp lit by
//   it would stay lit for as long as the pool calls, whatever became of the agent.
// - when the server answered: no answer's body says it, and the TypeScript client passes on no header.
// - what it does, since when: `doing`, on the same row, holds the words, 200 characters of them at most.
//   `doing_at` looks like the instant and is not: it is when a report last said the words, moved by each
//   that says them again, and never since when the agent does it.
// - how much of its checklist is done: no report says it, and nothing keeps it.
import type { Within } from "firstorder-kit/frame";

import type { Done, FramePort } from "../../../shell/port.ts";

/** What the adapter is given, since it does not get it from the server yet. */
export interface Lacking {
  /** The actor that reads the page: `GET /v1/caller` says it, and the adapter does not ask it yet. */
  readonly reader: string;
  /** A person's name, by their actor's id: no endpoint reads the organisation's people. */
  readonly name: (actor: string) => string;
  /** What holds the piece: a card names its board by id, no endpoint reads a board's name, and no field of a card names its plan. */
  readonly within: readonly Within[];
  /** The money, in whole dollars, which no card's view holds. */
  readonly spend: number;
  readonly limit: number;
  /** Why the platform stopped it: the tag that says it is stopped holds no words. */
  readonly stopped: string;
  /** Where the last work of the agent is saved, once a person took the piece over. */
  readonly saved: string;
  /** What an answer rests on: how a card closed is said in words alone. */
  readonly evidence: readonly string[];
  /** When a comment, or an answer, reached the agent, by the comment's id or the ask's: no line says that it did. */
  readonly reached: (words: string) => string | undefined;
  /** Finds pieces: no endpoint finds one by its words. */
  readonly search: FramePort["search"];
  /** No command pauses a card. A pause is no tag, though the tag `paused` says that one was made. */
  readonly pause: () => Done;
  readonly resume: () => Done;
  /** No command clears a quarantine. */
  readonly clear: () => Done;
}
