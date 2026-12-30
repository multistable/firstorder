// SPDX-License-Identifier: Apache-2.0
// The two type styles that a page's sentences are set in.

/** A type style of sentences: `m` for what is read first, `s` for what stands beside it. */
export type Style = "m" | "s";

/** Returns the class of a type style. */
export function styled(style: Style): string {
  return `k-text-${style}`;
}
