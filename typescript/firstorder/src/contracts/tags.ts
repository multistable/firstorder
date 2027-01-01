// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/tags.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What the reads of the collection answer: `ListAnswered`, a page of its objects; `ReadAnswered`, one of them; and `Refused`, where either was refused.
 */
export interface Tags {
  [k: string]: unknown;
}

/**
 * One page of a list, 100 of its things at the most: what it lists, how many that is, how many there are in all, whether it was cut, where the next one begins and, where it was cut or lists nothing, what to know of the rest.
 */
export interface Page {
  /**
   * What it lists, in the list's own order: the list's first things, or those after the one that its caller named.
   */
  items: Tag[];
  /**
   * How many it lists.
   */
  count: number;
  /**
   * How many there are in all, with those that it leaves out.
   */
  total: number;
  /**
   * Whether it was cut: whether more stand after the last that it lists.
   */
  truncated: boolean;
  /**
   * After which thing the next page begins, where more stand after the last that it lists: what its reader gives as `after`, as it stands here, to read on. Absent from the last page, and from each page of a list that takes no `after`.
   */
  after?: string;
  /**
   * Where the page was cut, what to know of the rest, and where it is empty, what was read, in one sentence. Absent from every other page.
   */
  guidance?: string;
}

/**
 * An object of a collection: its id, which state of it this is, who manages it, what a client wrote of it, the values in force beside that, and what the server observed of it.
 */
export interface Tag {
  /**
   * Its id, which its maker chose.
   */
  id: Id;
  /**
   * Which state of it this is, for a write to send back.
   */
  etag: Etag;
  /**
   * How many writes to its spec it has had.
   */
  generation: Generation;
  /**
   * Who manages it. Absent while it is managed by hand.
   */
  managed_by?: ManagedBy;
  /**
   * What a client wrote of it, and only that.
   */
  spec: TagSpec;
  /**
   * Each value in force that its spec leaves out, by the field's name, with where it comes from.
   */
  defaults: {
    [k: string]: InForce;
  };
  /**
   * What the server observed of it.
   */
  status: Status;
}

/**
 * An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
 */
export type Id = string;

/**
 * What a client sends back to say which state of an object it read. It is opaque: a client compares it and never reads into it.
 */
export type Etag = string;

/**
 * How many writes to its spec an object has had, from 1, at most 2^53 − 1. It rises on a write to the spec alone.
 */
export type Generation = number;

/**
 * The manager of an object that one manages, and that manager's own id.
 */
export interface ManagedBy {
  /**
   * Which manager it is.
   */
  manager: Manager;
  /**
   * The manager's own id.
   */
  id: ManagerId;
}

/**
 * Who manages an object, from a set that may grow: a manager that writes it with no person at hand. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `files`: A folder's applier, which writes the objects of a folder of files. `terraform`: A Terraform workspace.
 */
export type Manager = string;

/**
 * Each value of `Manager` that its contract knows.
 */
export const MANAGER_VALUES = [
  "files",
  "terraform",
] as const;

/**
 * A value of `Manager` that its contract knows.
 */
export type KnownManager = (typeof MANAGER_VALUES)[number];

/**
 * A manager's own id: which folder's applier, or which Terraform workspace.
 */
export type ManagerId = string;

/**
 * A declared tag: its meaning in words, and its effects.
 */
export interface TagSpec {
  /**
   * What the tag means, in words that an agent reads.
   */
  means: string;
  /**
   * The group of tags that it is one of. Absent from a tag of no group.
   */
  group?: GroupName;
  /**
   * Who besides an engineer may add the tag or remove it. Absent, or empty, where only an engineer may. Of the tag `paused` it gives nobody anything, since a pause and a resume alone move that one.
   */
  set_by?: Setter[];
  /**
   * Whom the cards that the tag brings go to, and how many it may bring a day. Absent from a tag that routes nothing.
   */
  route?: Route;
  /**
   * The type of card that the tag gives. Absent from a tag that gives none.
   */
  type?: TagType;
  /**
   * Who may accept a card that carries the tag. Absent from a tag that says nothing of it.
   */
  accept?: Acceptance;
  /**
   * What the tag stops. Absent from a tag that stops nothing.
   */
  hold?: Hold;
  /**
   * How the turns of a card that carries the tag run. Absent from a tag that says nothing of it.
   */
  runner?: Runner;
  /**
   * What the work of a card that carries the tag may reach. Absent from a tag that says nothing of it.
   */
  scope?: Scope;
  /**
   * The checks and statuses that must pass before a stage. Absent, or empty, where there are none.
   */
  require?: Requirement[];
}

/**
 * A group of tags, of which a card carries one at most.
 */
export type GroupName = string;

/**
 * Who besides an engineer may add a guarded tag or remove it, written `kind:<kind>` or `actor:<name>`.
 */
export type Setter = string;

/**
 * Whom the cards that a tag brings go to, its lead, and how many it may bring a day.
 */
export interface Route {
  /**
   * The lead: the person whom the cards go to, by their email address.
   */
  lead: Email;
  /**
   * How many cards the tag may bring to a board in a day. Absent where there is no limit.
   */
  cap_per_day?: number;
}

/**
 * A person's email address: a name, one `@` and a place, with no white space and no control character. The case of its letters is kept as it is written. The place needs no dot, so that `ada@localhost` is one.
 */
export type Email = string;

/**
 * The type of card that a tag gives.
 */
export interface TagType {
  /**
   * The type.
   */
  is: CardType;
  /**
   * Whether a card of it waits for a person's yes before its work begins. Absent where the board's word for the type holds.
   */
  gated?: boolean;
}

/**
 * The name of a type of card, which a board's policy declares.
 */
export type CardType = string;

/**
 * Who may accept a card that carries a tag, written `{ by = "<who>" }`, with `actors` where `by` is `creator` and nowhere else.
 */
export interface Acceptance {
  /**
   * Who.
   */
  by: Accepter;
  /**
   * The actors, by their names, where `by` is `creator`. Absent everywhere else.
   */
  actors?: ActorName[];
}

/**
 * Who may accept a card that carries a tag, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `engineer`: The card's engineer. `creator`: The card's creator. `nobody`: No one.
 */
export type Accepter = string;

/**
 * Each value of `Accepter` that its contract knows.
 */
export const ACCEPTER_VALUES = [
  "engineer",
  "creator",
  "nobody",
] as const;

/**
 * A value of `Accepter` that its contract knows.
 */
export type KnownAccepter = (typeof ACCEPTER_VALUES)[number];

/**
 * An actor as the policy names them: an extension by its name, or a person by their email address.
 */
export type ActorName = string;

/**
 * What a tag stops.
 */
export interface Hold {
  /**
   * What it stops.
   */
  what: Stops;
}

/**
 * What a hold stops, from the most to the least, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `turns`: Every turn: a running turn is stopped and none begins. `writes`: Every write: turns go on with a token that only reads, and nothing lands. `landing`: Landing: turns go on, nothing lands, and a queued pull request is taken out.
 */
export type Stops = string;

/**
 * Each value of `Stops` that its contract knows.
 */
export const STOPS_VALUES = [
  "turns",
  "writes",
  "landing",
] as const;

/**
 * A value of `Stops` that its contract knows.
 */
export type KnownStops = (typeof STOPS_VALUES)[number];

/**
 * How the turns of a card that carries a tag run. Flow judges each part; until it does, each is kept as written.
 */
export interface Runner {
  /**
   * The model. Absent where the tag names none.
   */
  model?: string;
  /**
   * The model to take when the first is overloaded. Absent where there is none.
   */
  fallback?: string;
  /**
   * How hard the model works. Absent where the tag says nothing of it.
   */
  effort?: string;
  /**
   * How many steps a turn may take. Absent where the tag sets no limit.
   */
  steps?: number;
  /**
   * Whether the turns run on the fake model, which costs nothing. Absent where they do not.
   */
  fake?: boolean;
  /**
   * What the turns run as in the cloud, by the name that the policy gives it. Absent where they run as their kind of session does.
   */
  runs_as?: string;
}

/**
 * What the work of a card that carries a tag may reach. Access judges it; until it does, each part is kept as written.
 */
export interface Scope {
  /**
   * The repositories to clone. Absent, or empty, where the tag adds none.
   */
  repos?: string[];
  /**
   * The paths that the work may change, as path rules. Absent, or empty, where the tag limits none.
   */
  paths?: string[];
}

/**
 * A condition that must hold before a stage: one of the card's checks, or a named status that the forge reports on the pull of one repository of the change. It is written with `before` and one of `check` or `status`, and a `status` with its `repository`.
 */
export interface Requirement {
  /**
   * The check, by its name. Absent where the requirement is a named status.
   */
  check?: CheckName;
  /**
   * The named status, by its name. Absent where the requirement is a check.
   */
  status?: StatusName;
  /**
   * The repository whose pull owes the named status. Absent where the requirement is a check.
   */
  repository?: RepositoryName;
  /**
   * The stage that it holds up.
   */
  before: Stage;
}

/**
 * A check's name, which is its id among the checks of one subject.
 */
export type CheckName = string;

/**
 * A named status, by its name: what the forge calls a check, or a commit's status.
 */
export type StatusName = string;

/**
 * A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
 */
export type RepositoryName = string;

/**
 * What a check holds up until it passes, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `brief`: Handing in the brief. `build`: The first build. `landing`: The move into landing. `merge`: Every merge. `done`: Closing the card.
 */
export type Stage = string;

/**
 * Each value of `Stage` that its contract knows.
 */
export const STAGE_VALUES = [
  "brief",
  "build",
  "landing",
  "merge",
  "done",
] as const;

/**
 * A value of `Stage` that its contract knows.
 */
export type KnownStage = (typeof STAGE_VALUES)[number];

/**
 * A value in force that a spec leaves out, and where it comes from.
 */
export interface InForce {
  /**
   * The value, as the field of the spec would write it. Absent where the source alone knows it and the program has not read it there.
   */
  value?: unknown;
  /**
   * Where it comes from.
   */
  from: Source;
}

/**
 * Where a value in force comes from, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `binary`: The program, which gives it. `forge`: The forge that holds the repository, which alone says the value: it is absent until the program has read it there.
 */
export type Source = string;

/**
 * Each value of `Source` that its contract knows.
 */
export const SOURCE_VALUES = [
  "binary",
  "forge",
] as const;

/**
 * A value of `Source` that its contract knows.
 */
export type KnownSource = (typeof SOURCE_VALUES)[number];

/**
 * An object's status: the server's alone, which no write sets.
 */
export interface Status {
  /**
   * The generation that the server last acted on.
   */
  observed: Generation;
  /**
   * What the object is waiting on or failing at; none where it waits on nothing.
   */
  conditions: Condition[];
}

/**
 * What an object is waiting on or failing at, said where one word of state would say too little.
 */
export interface Condition {
  /**
   * What the condition is about, as one word: `Removing` is an object whose removal has begun.
   */
  type: string;
  /**
   * Whether it holds.
   */
  holds: Holds;
  /**
   * Why it holds as it does, as one word.
   */
  reason: string;
  /**
   * Why it holds as it does, in a sentence.
   */
  message: string;
  /**
   * Since when it has held as it does.
   */
  since: Time;
}

/**
 * Whether a condition holds: one of three, a closed set.
 */
export type Holds = "true" | "false" | "unknown";

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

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
 * The answer of a command that did what was asked.
 */
export interface ListAnswered {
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
  result: Page;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * The answer of a command that did what was asked.
 */
export interface ReadAnswered {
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
  result: Tag;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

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
