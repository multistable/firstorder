// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/events.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * One line of the log.
 */
export interface Entry {
  /**
   * The line's number in the whole log, which orders every line.
   */
  seq: number;
  /**
   * The card that the line is about. Absent from a line about the install, and present where `revision` is.
   */
  card?: string;
  /**
   * The card's revision after the line: how many lines the card has, this one the last, from 1. Absent from a line about the install, and present where `card` is.
   */
  revision?: number;
  /**
   * When the line was written, by the database's clock.
   */
  at: string;
  /**
   * Who did what the line says.
   */
  actor: string;
  /**
   * Through which door the act came.
   */
  via: string;
  /**
   * The number of the policy that judged the act.
   */
  policy: number;
  /**
   * The `seq` of the line that led to this one. Absent from a line that no other line led to.
   */
  cause?: number;
  /**
   * Which case this is, from a set that may grow. The definition named for it is what `payload` holds. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card.created`: A card was created. `card.edited`: A card's title, body, type or priority changed. `card.moved`: A card moved from one role to another. `card.accepted`: A person accepted a card, and its work may begin. `card.declined`: A person declined a card. `card.closed`: A card was closed. `card.reopened`: A closed card was opened again. `card.split`: A card's work was split among new cards. `card.taken`: A person took a card, and the program stopped acting on it. `card.handed_back`: A person handed a card back to the program. `card.assigned`: A card was given an engineer. `comment.added`: Words were added to a card. `comment.edited`: A comment was written again. `comment.withdrawn`: A comment was withdrawn. `note.added`: An agent noted a step that it took, for people to see. `tag.added`: A tag was added to a card. `tag.removed`: A tag was taken away from a card. `link.added`: A card was tied to a thing outside it, or to another card. `link.removed`: A link was taken away. `file.attached`: A file was attached to a card. `ask.put`: An ask was put to a person. `ask.shown`: An ask reached its addressee. `ask.answered`: An ask was answered. `ask.withdrawn`: An ask was withdrawn. `check.set`: A check was set, or its state changed. `check.waived`: A check was waived. `turn.started`: A turn began, in a session of its card. `attempt.lost`: An attempt of a turn went without a result, and the turn goes on with its next. `turn.stopping`: The program asked a turn to stop. `turn.ended`: A turn ended. `card.handed_on`: The program handed a card to a person, since its work on it could go no further. `pull.opened`: The engine found open a pull that a link ties to the card. `pull.merged`: The engine found merged a pull that a link ties to the card. `pull.closed`: The engine found closed without merging a pull that a link ties to the card.
   */
  kind: string;
  /**
   * The case's own fields, as the definition named for its `kind` says.
   */
  payload: {};
}
