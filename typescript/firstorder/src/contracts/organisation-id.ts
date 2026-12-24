// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/organisation-id.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * An organisation, by its id: a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens. It holds no underscore, so that a text whose parts an underscore sets off can hold it.
 */
export type OrganisationId = string;
