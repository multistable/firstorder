// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/receipt.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What a command was answered: committed, or refused by a refusal that the same command meets again, and nothing else, so that no newer program adds a case. A refusal that is worth trying again is never a receipt, so that the command sent again after it is judged anew.
 */
export type Receipt =
  | {
      committed: Committed;
    }
  | {
      refused: Refusal;
    };

/**
 * What a committed command wrote: the card that it acted on, the card's revision after it, and the `seq` of each line that it wrote, in their order.
 */
export interface Committed {
  /**
   * The card that the command acted on.
   */
  card: CardId;
  /**
   * The card's revision after the command: how many lines the card has.
   */
  revision: number;
  /**
   * The `seq` of each line that the command wrote, in their order.
   */
  seqs: Seq[];
  /**
   * That the words of the command are held, in a sentence for the agent that sent them: they are kept private, for the card's engineer, and the command is done. Absent where they are kept as they were sent, and of a note, which is held too and waits for nobody.
   */
  held?: string;
  /**
   * What stands of the card's asks once the command passed held words on, in a sentence for whoever sent it: that the ask to pass them on is settled, and whether another ask on the card still waits, or that the card is closed. Absent of any other command.
   */
  passed?: string;
}

/**
 * A card's id.
 */
export type CardId = string;

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;
