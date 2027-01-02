// SPDX-License-Identifier: Apache-2.0
// Which acts the page of a piece is given, by how the piece stands, and which of them its reader may take: by the
// permission that the contract says the act's command asks.
import { readFileSync } from "node:fs";

import type { CardView } from "firstorder/contracts/card-view";
import { PERMISSION_VALUES } from "firstorder/contracts/permissions";
import { afterEach, expect, test, vi } from "vitest";

import { type Beside, CARD, CLOSED, CREATED, reading, STOPPED } from "../helpers/card.ts";
import { opensPiece, read } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Reads a card as the app mounts its page, and returns the acts that the page is given. */
async function givenOf(holds: Partial<CardView>, beside: Beside): Promise<string[]> {
  serve(reading({ ...CARD, ...holds }, [CREATED], beside));
  const { calls } = opensPiece();
  await calls.who();
  const given = await calls.whole();
  return given.kind === "read" && given.facts.piece !== undefined
    ? Object.keys(given.facts.acts).toSorted()
    : [];
}

/** That a tag holds a card. */
const HELD: Beside = { why: { code: "held_by_tag", says: "The tag holds it." } };

/** How a card stands, by what it holds and what the server says beside it, and the acts that its page is given. */
const GIVEN: readonly (readonly [string, Partial<CardView>, Beside, readonly string[]])[] = [
  ["waits to start", {}, {}, ["close", "comment", "pause", "takeOver"]],
  ["a person holds", { holder: STOPPED.holder }, {}, ["close", "comment", "handBack", "pause"]],
  ["is paused", { paused: STOPPED.paused }, {}, ["close", "comment", "resume", "takeOver"]],
  ["a tag holds", {}, HELD, ["close", "comment", "takeOver"]],
  ["waits for a yes", { role: "waiting_for_yes" }, {}, ["comment", "pause", "takeOver"]],
  ["is closed", CLOSED, {}, ["comment", "reopen"]],
  ["is closed, and that a person holds", { ...CLOSED, ...STOPPED }, {}, ["comment", "reopen"]],
];

/**
 * The page is given the acts that its piece takes as it stands, and no other.
 *
 * Scenario: a card is read as the app mounts its page, by somebody who may do everything, in each way that it stands.
 *
 * Expected behavior:
 * - one that nobody paused can be paused, but where a tag holds it, and one that is paused let go on; it can be taken
 *   over, or handed back where a person holds it;
 * - it can be closed, but where it waits for a yes, which ends by a no; one that is closed can be opened again, and is
 *   handed back by nobody;
 * - words can be written on each, and no act answers an ask, nor restarts anything.
 */
test.for(GIVEN)("a piece that %s has the acts that it takes", async ([, holds, beside, acts]) => {
  await expect(givenOf(holds, beside)).resolves.toEqual(acts);
});

/** What the contract says of each endpoint: by its path, and then its method, what it asks of each way to sign in. */
interface Api {
  readonly paths: Readonly<
    Record<string, { readonly post?: { readonly security: readonly Record<string, string[]>[] } }>
  >;
}

/** Returns the permissions that the contract says a command to the card asks of whoever signed in, by where it was sent. */
function asksOf(to: string | undefined): readonly string[] {
  const contract = new URL("../../../../contracts/api.json", import.meta.url);
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the contract is a document of OpenAPI, whose endpoints say this each
  const { paths } = JSON.parse(readFileSync(contract, "utf8")) as Api;
  const endpoint = paths[`/v1/orgs/{org}/cards/{card}/${to?.split("/").at(-1) ?? ""}`];
  return endpoint?.post?.security.flatMap((way) => way["sign-in"] ?? []) ?? [];
}

/** Each act that a piece takes, with a card that takes it as it stands. */
const TAKEN = [
  ["pause", CARD],
  ["takeOver", CARD],
  ["close", CARD],
  ["comment", CARD],
  ["askForChanges", CARD],
  ["resume", { ...CARD, ...STOPPED }],
  ["handBack", { ...CARD, ...STOPPED }],
  ["reopen", { ...CARD, ...CLOSED }],
] as const;

/**
 * Whether the reader may take an act is said by the permission that the server asks for it.
 *
 * Scenario: each act is taken once, on a card that takes it. The card is then read by somebody who holds every
 * permission but the one that the contract says the act's command asks, and by somebody who holds that one alone.
 *
 * Expected behavior:
 * - the first may not take the act, and the second may, and the page names the role that the reader has.
 */
test.for(TAKEN)("%s is for whoever holds what its command asks", async ([act, card]) => {
  const { port, asked } = await read(card, [CREATED]);
  await port.acts[act]?.("It is not needed");
  const asks = asksOf(asked.at(-1)?.to);
  const others = PERMISSION_VALUES.filter((one) => !asks.includes(one));
  const less = await read(card, [CREATED], { may: { role: "viewer", holds: others } });
  const least = await read(card, [CREATED], { may: { role: "viewer", holds: asks } });

  expect(asks).toHaveLength(1);
  expect([port, less.port, least.port].map(({ may: { holds } }) => holds[act])).toEqual([
    true,
    false,
    true,
  ]);
  expect(less.port.may.role).toBe("viewer");
});
