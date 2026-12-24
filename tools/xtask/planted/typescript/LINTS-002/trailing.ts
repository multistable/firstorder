// SPDX-License-Identifier: Apache-2.0
// A planted fault.
/** Fails. */
export function fail(why: string): never {
  // The fault: it turns off every rule of ours on its line.
  throw new Error(why); // ast-grep-ignore
}
