// SPDX-License-Identifier: Apache-2.0
// A planted fault.
/** Fails. */
export function fail(why: string): never {
  // The fault, two lines down: it turns off every rule of ours on its line.
  // oxlint-disable-next-line eslint/no-inline-comments -- the word stands where it does the most
  throw new Error(why); // ast-grep-ignore
}
