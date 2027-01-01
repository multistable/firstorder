// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/consent-arrival.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * The body of an arrival of the kind `consent`: a member came back with a consent, which waits for the engine. It names the consent and says nothing of it, since an arrival that is never taken is kept with its body: what the consent is, its code among it, stands where the consent is kept, in the same organisation, and is read there alone.
 */
export interface ConsentArrival {
  /**
   * The consent, by its id.
   */
  consent: ConsentId;
}

/**
 * A consent's id, which whatever keeps the consent makes at random, and by which whatever acts on it names it: so the code that came with the consent is never what names it.
 */
export type ConsentId = string;
