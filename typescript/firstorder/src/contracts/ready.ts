// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/ready.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * Which build the program is, which `/readyz` answers whether or not the program is ready: the answer's status alone says whether it is. It holds nothing else, since anyone may ask.
 */
export interface Readiness {
  /**
   * The program's version: of a merge's build, the merge's version, as `0.1.0-alpha.1.17`, under which its image is published; of any other, the version that its source states, as `0.1.0-alpha.1`.
   */
  version: string;
  /**
   * The commit that a merge's program was built from, by its id, forty lowercase hexadecimal digits; or `unreleased`, which no commit's id can be, of any other build, as one made on a person's machine.
   */
  build: string;
}
