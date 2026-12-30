// SPDX-License-Identifier: Apache-2.0
// Which page a link may lead to. The compiler holds it: `tsc` reads this file as it reads the app, and
// refuses a mark `@ts-expect-error` whose line has no error.
import { expect, test } from "vitest";

import { pieceOf } from "../src/pages/piece/adapter/adapter.ts";
import { addressOf } from "../src/shell/link.ts";

/**
 * No link leads to the page of a piece while its adapter lacks a fact or an act.
 *
 * Scenario: the address of a piece's page is asked for, in code that the compiler is to refuse.
 *
 * Expected behavior:
 * - the compiler refuses the pattern, since the page's folder gives it as not built;
 * - the address itself is filled as the table has it, its key escaped, for the day that the page is
 *   built.
 */
test("no link leads to a page that is not built", () => {
  // @ts-expect-error -- the page of a piece is not built, so its pattern is none that a link may take
  expect(addressOf("/pieces/:piece", { piece: "PLT 28" })).toBe("/pieces/PLT%2028");
});

/**
 * The piece's adapter gives no port without what the server does not answer.
 *
 * Scenario: the adapter is called as a page built for a reader would call it, with nothing for what it
 * lacks, in code that the compiler is to refuse. No server is there to answer it.
 *
 * Expected behavior:
 * - the compiler refuses the call, so that no page can be drawn by it until it lacks nothing;
 * - the call that is made all the same is refused, in the words of the TypeScript client.
 */
test("the adapter gives no port while it lacks something", async () => {
  const nowhere = { url: "nowhere", token: "none" };
  const at = { org: "quillmoor", piece: "PLT-28", now: "2026-12-10T14:20:00Z" };

  // @ts-expect-error -- it lacks facts and acts, which the app has no value for
  await expect(pieceOf(nowhere, at)).resolves.toEqual({
    kind: "refused",
    refused: {
      message:
        "The call holds what no request of HTTP can carry to its endpoint, so nothing was sent.",
    },
  });
});
