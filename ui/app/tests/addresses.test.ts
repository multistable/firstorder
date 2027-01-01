// SPDX-License-Identifier: Apache-2.0
// The table of the app's addresses: which page stands at an address, and what the address holds.
import { expect, test } from "vitest";

import { ADDRESSES, addressed, askAt, askIn, pageAt } from "../src/shell/addresses.ts";

/**
 * Every page of the app stands in the table at its address.
 *
 * Scenario: an address of each page is looked up, three of them with a name in it.
 *
 * Expected behavior:
 * - each finds its own pattern, and the names that it holds, an escaped one as it reads;
 * - the addresses looked up reach every pattern of the table.
 */
test("each page is found at its address, with the words that it holds", () => {
  const found = [
    "/",
    "/projects",
    "/projects/platform",
    "/plans/PLT%207",
    "/pieces/PLT-28",
    "/settings",
    "/sign-in",
  ].map((path) => {
    const at = addressed(path);
    return [at?.pattern, at?.held];
  });

  expect(found).toEqual([
    ["/", {}],
    ["/projects", {}],
    ["/projects/:project", { project: "platform" }],
    ["/plans/:plan", { plan: "PLT 7" }],
    ["/pieces/:piece", { piece: "PLT-28" }],
    ["/settings", {}],
    ["/sign-in", {}],
  ]);
  expect(found.map(([pattern]) => pattern)).toEqual(ADDRESSES.map(([pattern]) => pattern));
});

/**
 * An address that the table does not hold finds no page, and draws nothing.
 *
 * Scenario: five addresses are looked up: an unknown word, a page with a word too many, a piece with
 * no key, a page with a stroke after it, and none at all.
 *
 * Expected behavior:
 * - none finds a page, and none draws anything.
 */
test("an address that no page has draws nothing", () => {
  const paths = ["/nowhere", "/settings/more", "/pieces/", "/projects/platform/", ""];

  expect(paths.filter((path) => addressed(path) !== undefined)).toEqual([]);
  expect(paths.filter((path) => pageAt(path) !== null)).toEqual([]);
});

/**
 * An address whose escaped text cannot be read holds it as it stands.
 *
 * Scenario: a piece's address holds a stroke of an escape that is cut short.
 *
 * Expected behavior:
 * - its page is found, and the key is the text of the address.
 */
test("a key that is no escaped text is held as it stands", () => {
  expect(addressed("/pieces/50%")?.held).toEqual({ piece: "50%" });
});

/**
 * The address of an ask is that of its piece's page, with the ask in the fragment.
 *
 * Scenario: the address of an ask is made, and that of one whose piece and id hold what an address escapes.
 * Each is then read as a browser gives it, its path apart from its fragment.
 *
 * Expected behavior:
 * - the first is the piece's own address, then `#` and the ask's id;
 * - the path of each finds the page of its piece, and the fragment says the ask, both as they were given.
 */
test("the address of an ask is its piece's page, with the ask in the fragment", () => {
  const asks = [
    ["PLT-28", "k-2"],
    ["PLT 28/a", "k#2 ?"],
  ] as const;
  const read = asks.map(([piece, ask]) => {
    const { pathname, hash } = new URL(askAt(piece, ask), "http://127.0.0.1:1");
    return [addressed(pathname)?.pattern, addressed(pathname)?.held, askIn(hash)];
  });

  expect(askAt("PLT-28", "k-2")).toBe("/pieces/PLT-28#k-2");
  expect(read).toEqual(asks.map(([piece, ask]) => ["/pieces/:piece", { piece }, ask]));
});

/**
 * A fragment that names no ask says none, and one that is no escaped text is held as it stands.
 *
 * Scenario: the fragment of an address is read that has none, one that is empty, and one that is cut short
 * in an escape.
 *
 * Expected behavior:
 * - the first two name no ask, and the third the text that it holds.
 */
test("a fragment that names no ask says none", () => {
  expect(["", "#", "#50%"].map((fragment) => askIn(fragment))).toEqual([
    undefined,
    undefined,
    "50%",
  ]);
});
