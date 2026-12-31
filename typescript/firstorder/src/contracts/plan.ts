// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/plan.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * A plan: a project's brief, handed in and accepted revision by revision. Its pieces become cards one at a time, as what each needs lands.
 */
export interface Plan {
  /**
   * The shape of a brief's body that it is written in.
   */
  v: Second;
  /**
   * The revision of the plan that it was written against. Absent from a project's first plan.
   */
  on?: number;
  /**
   * What will be true when the project is done, in a paragraph. A plan without one is refused.
   */
  aim?: string;
  /**
   * What keeps unfinished work from users, in a sentence: a flag, a place that nobody is sent to, or that there are no users yet. A plan without one is refused.
   */
  behind?: string;
  /**
   * What the project may spend, in whole US dollars; accepting the plan accepts it. Absent where only its cards' own limits and the organisation's bind it.
   */
  budget?: number;
  /**
   * What a fresh session must know to work under the plan. Absent where the plan says nothing more.
   */
  context?: string;
  /**
   * What is out of the project's scope. Absent where the plan names nothing.
   */
  not_doing?: string[];
  /**
   * When work under the project halts and a person is asked, beyond its budget and its milestones. Absent where the plan names nothing.
   */
  stops_when?: string[];
  /**
   * What will be proven: one criterion at least, or the plan is refused.
   */
  criterion?: Criterion[];
  /**
   * The decisions (of a plan) that it rests on. Absent where it rests on none.
   */
  decision?: PlanDecision[];
  /**
   * Its pieces that have not landed, in order. Absent where it lists none.
   */
  piece?: Piece[];
  /**
   * Its milestones. Absent where it names none.
   */
  milestone?: Milestone[];
  /**
   * What is not yet known. Absent where the plan says nothing is.
   */
  open?: OpenQuestion[];
  /**
   * What the work taught that changed the plan. Absent where it taught nothing yet.
   */
  learned?: Learned[];
}

/**
 * The second shape of a brief's body, which a plan is written in: the number 2, since a card's own brief is the first.
 */
export type Second = 2;

/**
 * One criterion of a plan: a numbered statement of what will be proven, and how it will be known. A piece and a milestone name it by its number, so that what is to be proven is said once.
 */
export interface Criterion {
  /**
   * Its number, by which the plan's pieces and milestones name it.
   */
  number: number;
  /**
   * What will be true, in a sentence.
   */
  says: string;
  /**
   * How it will be known.
   */
  oracle: Oracle;
  /**
   * Who will know it, and where, for a trial. Absent where the oracle says enough.
   */
  by?: string;
}

/**
 * The oracle of a criterion: how it will be known, from a set that may grow. A command that holds a value that the program does not know is refused as invalid. Known values: `reference`: A reference that the outcome is compared with. `cases`: Recorded cases that the outcome is run against. `hidden_scenarios`: Scenarios that run as a check of a repository that no build is given, so that a build sees their answer and never their text. `trial`: A trial by a named person in a named place.
 */
export type Oracle = string;

/**
 * Each value of `Oracle` that its contract knows.
 */
export const ORACLE_VALUES = [
  "reference",
  "cases",
  "hidden_scenarios",
  "trial",
] as const;

/**
 * A value of `Oracle` that its contract knows.
 */
export type KnownOracle = (typeof ORACLE_VALUES)[number];

/**
 * A decision (of a plan): an answered ask of the project's card that the plan rests on, by the ask's number among the card's asks, with the earlier decisions that it replaces.
 */
export interface PlanDecision {
  /**
   * The ask's number on the project's card.
   */
  ask: number;
  /**
   * The numbers of the asks of the earlier decisions that it reverses. Absent where it reverses none.
   */
  reverses?: number[];
}

/**
 * One piece of a plan: a part of the project's work that becomes a card of its own. A piece with no brief is coarse, and is not cut.
 */
export interface Piece {
  /**
   * Its id.
   */
  id: Id;
  /**
   * Its title, which its card takes.
   */
  title: string;
  /**
   * The pieces that must land, and the milestones that must pass, before it is cut, by their ids. Absent where it needs nothing.
   */
  needs?: Id[];
  /**
   * Its card's type, one of its board's: `change` where the plan says none.
   */
  type?: CardType;
  /**
   * How large it is. Absent where the plan does not say.
   */
  size?: Size;
  /**
   * The repositories that its card's change reaches. Absent where it names none.
   */
  repositories?: RepositoryName[];
  /**
   * The tags that its card will carry, none of the project's among them unless named here. Absent where it names none.
   */
  tags?: TagId[];
  /**
   * Who will hold its card: the program where the plan says none.
   */
  holder?: PieceHolder;
  /**
   * The numbers of the criteria that it proves. Absent where it proves none, and then `done_when` says when it is done.
   */
  proves?: number[];
  /**
   * When it is done, in a sentence, where it proves no criterion. Absent where it proves one.
   */
  done_when?: string;
  /**
   * How to take it back, where it is risky. Absent where the plan does not say.
   */
  undo?: string;
  /**
   * Its brief, which its card takes when it is cut. Absent while it is coarse.
   */
  brief?: string;
}

/**
 * The id of a piece or of a milestone, which stays the same across a plan's revisions. A piece's `needs` names pieces and milestones alike, so one id never names both.
 */
export type Id = string;

/**
 * The name of a type of card, which a board's policy declares.
 */
export type CardType = string;

/**
 * The size of a piece: one of three steps of one scale, published closed, since a step added would change what the others mean.
 */
export type Size = "s" | "m" | "l";

/**
 * A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
 */
export type RepositoryName = string;

/**
 * A tag's id, by which the policy declares the tag and a card carries it: a slug, in the form of every object's id, that names one tag in the whole organisation. A tag that the policy does not declare has an id of the same form, since the policy may declare it later, and it is then the same tag.
 */
export type TagId = string;

/**
 * The holder (of a piece): who will hold its card once it is cut, by its sort alone, since the person is the project's engineer; from a set that may grow, as a card's holder is. A command that holds a value that the program does not know is refused as invalid. Known values: `program`: The program, whose agents work its card. `person`: A person: the project's engineer holds its card, and no agent works it.
 */
export type PieceHolder = string;

/**
 * Each value of `PieceHolder` that its contract knows.
 */
export const PIECE_HOLDER_VALUES = [
  "program",
  "person",
] as const;

/**
 * A value of `PieceHolder` that its contract knows.
 */
export type KnownPieceHolder = (typeof PIECE_HOLDER_VALUES)[number];

/**
 * One milestone of a plan: a point where evidence is gathered and a person signs before the pieces that name it are cut.
 */
export interface Milestone {
  /**
   * Its id, in the same set as the pieces' ids.
   */
  id: Id;
  /**
   * Its title.
   */
  title: string;
  /**
   * The pieces whose landing makes it due, by their ids. Absent where it follows none.
   */
  after?: Id[];
  /**
   * The numbers of the criteria that must be met by then. Absent where it asks none.
   */
  criteria?: number[];
  /**
   * What its signer is shown, in a sentence. Absent where the plan does not say.
   */
  evidence?: string;
  /**
   * Its signer: the project's owner where the plan says none.
   */
  signs?: Signer & string;
  /**
   * What to try there, in a sentence; where is found out, never written. Absent where the plan does not say.
   */
  try?: string;
}

/**
 * The signer of a milestone: always a person, the project's owner, the relation that access states, written `owner`, or a person, by their actor's id.
 */
export type Signer = "owner" | ActorId;

/**
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

/**
 * A question that the plan cannot answer yet, and the piece that will find out.
 */
export interface OpenQuestion {
  /**
   * The question.
   */
  question: string;
  /**
   * The piece that will find out, by its id. Absent where none is planned yet.
   */
  found_by?: Id;
}

/**
 * What the work taught that changed the plan, with the piece that it came from.
 */
export interface Learned {
  /**
   * The piece that taught it, by its id.
   */
  from: Id;
  /**
   * What it taught, in a sentence.
   */
  says: string;
}
