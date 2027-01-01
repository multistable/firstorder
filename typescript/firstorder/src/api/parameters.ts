// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as asksPage from "../contracts/asks-page.ts";
import type * as cardsPage from "../contracts/cards-page.ts";
import type * as commands from "../contracts/commands.ts";
import type * as feed from "../contracts/feed.ts";
import type * as organisationId from "../contracts/organisation-id.ts";

/** The organisation, by its id: the one that the caller's credential names. */
export interface Org {
  org: organisationId.OrganisationId;
}

/** The card, by its id, or, in a path under `cards`, by its key. */
export interface Card {
  card: string;
}

/** The turn, by its number on its card, as the attempt's claim gives it. */
export interface Turn {
  turn: string;
}

/** The pool, by its id: the one whose token its runner shows, or the one to make. */
export interface Pool {
  pool: string;
}

/** The board, by its id. */
export interface Board {
  board: string;
}

/** The tag, by its id. */
export interface Tag {
  tag: string;
}

/** The app that the delivery is told to, by the name of its forge: `github`. */
export interface App {
  app: string;
}

/** The repository, by its id, and never by its name at the forge. */
export interface Repository {
  repository: string;
}

/** The command's key, which the caller makes at random for each command: 1 to 255 visible ASCII characters. The same command sent again under it is answered as it was the first time, and writes nothing. */
export interface Key {
  key: string;
}

/** That there is no object of the id that the path names, as `*`: the request makes one, and is refused `already_exists` where there is one. */
export interface IfNoneMatch {
  ifNoneMatch: string;
}

/** The revision of the card that the caller read. The command is refused `stale` where the card is at another. */
export interface Expect {
  expect?: number;
}

/** The line after which the page begins, by its `seq`: the `after` of the page before, which its end holds. Without it the page begins at the log's first line. */
export interface After {
  after?: feed.Seq;
}

/** The one card whose lines the page holds, by its id. Without it the page is of the whole log. */
export interface OfCard {
  ofCard?: feed.CardId;
}

/** The most objects that the page holds. Without it the page holds 100 at the most. A page may hold fewer than it is asked for, where more would pass the bytes that a client reads: its `truncated` says whether more follow. */
export interface Limit {
  limit?: number;
}

/** The id after which the page begins, in the order of the ids, whether an object has it or not: the `after` of the page before. Without it the page begins at the collection's first object. */
export interface AfterId {
  afterId?: string;
}

/** The one board whose cards the list holds, by its id. Without it the list is of every board but those that the policy hides, whose cards are listed only where this names the board. */
export interface OfBoard {
  ofBoard?: cardsPage.BoardId;
}

/** The one role whose columns' cards the page holds. It narrows no count: `columns` tells of every role all the same. One that the program does not know is refused. */
export interface OfRole {
  ofRole?: commands.Role;
}

/** The one owner whose cards the list holds, by the id of their actor. */
export interface OfOwner {
  ofOwner?: cardsPage.ActorId;
}

/** The one holder whose cards the list holds: the program as `program`, no one as `no_one`, or a person by the id of their actor. */
export interface OfHolder {
  ofHolder?: string;
}

/** The one tag that each card of the list carries, by its id. */
export interface OfTag {
  ofTag?: cardsPage.TagId;
}

/** The one type that each card of the list is of, by its name. */
export interface OfType {
  ofType?: cardsPage.CardType;
}

/** The card after which the page begins, the newest first, by the number of the line that created it: the `after` of the page before. Without it the page begins at the newest. */
export interface AfterCard {
  afterCard?: string;
}

/** The one open card whose asks the list holds, by its id: every one that is not settled, whomever it waits for. Without it the list is of the asks that wait for the caller, on every open card that they may read. */
export interface AsksOfCard {
  asksOfCard?: asksPage.CardId;
}

/** The ask after which the page begins, the one put first first, by the number of the line that put it: the `after` of the page before, which holds its place though that ask was settled since. Without it the page begins at the one put first. */
export interface AfterAsk {
  afterAsk?: string;
}
