// SPDX-License-Identifier: Apache-2.0
// The keys by which React tells the values of a list apart, where a value has no id of its own.

/**
 * Returns each value of a list with a key that no other has: what it says, and how many before it say the
 * same. One that comes after them leaves their keys as they are.
 */
export function withKeys<One>(all: readonly One[]): (readonly [key: string, one: One])[] {
  const met = new Map<string, number>();
  return all.map((one) => {
    const says = JSON.stringify(one);
    const before = met.get(says) ?? 0;
    met.set(says, before + 1);
    return [`${String(before)} ${says}`, one];
  });
}
