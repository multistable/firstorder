// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/commands.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What a caller asks of a card, with its arguments.
 */
export interface Command {
  [k: string]: unknown;
}
