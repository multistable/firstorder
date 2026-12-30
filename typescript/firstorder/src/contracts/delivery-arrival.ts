// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/delivery-arrival.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * The body of an arrival of the kind `delivery`: a delivery that the forge sent the program, of its event and its body alone. Who takes one acts on it for the organisation whose inbox holds it, and asks nothing of who sent it. So who keeps one proves first that the forge signed the bytes that `body` holds, and finds the organisation from what they name; and its id is in the arrival's key alone.
 */
export interface DeliveryArrival {
  /**
   * The name of its event, which the forge says beside its body, and never in it.
   */
  event: EventName;
  /**
   * Its body, the text that the forge sent, character by character: the forge's own words, of which this contract says nothing.
   */
  body: string;
}

/**
 * The name of a delivery's event, as the forge writes it, which may be of an event that the program does not know.
 */
export type EventName = string;
