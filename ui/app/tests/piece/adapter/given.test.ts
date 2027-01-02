// SPDX-License-Identifier: Apache-2.0
// Which acts the page of a piece is given, by how the piece stands, with the presses that the page then has; and which
// of them its reader may take: by the permission that the contract says the act's command asks.
import { readFileSync } from "node:fs";

import type { CardView } from "firstorder/contracts/card-view";
import { PERMISSION_VALUES } from "firstorder/contracts/permissions";
import { afterEach, expect, test, vi } from "vitest";

import { Body } from "../../../src/pages/piece/body.tsx";
import type { Acts } from "../../../src/pages/piece/port.ts";
import { ask, type Beside, CARD, CLOSED, CREATED, STOPPED } from "../../helpers/card.ts";
import { still } from "../../helpers/piece.tsx";
import { pressesOf } from "../../helpers/presses.ts";
import { read } from "../../helpers/read.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** What the server says of a card: that a tag holds it; that it is closed; and that a person holds it, which it says of one that was declined too, until they hand it back. */
const HELD: Beside = { why: { code: "held_by_tag", says: "The tag holds it." } };
const SHUT: Beside = { why: { code: "closed", says: "The card is closed." } };
const TAKEN_OVER: Beside = { why: { code: "taken", says: "A person has taken the card over." } };

/** What it says of one that waits for a yes, or has none; and of one that waits for an answer. */
const AWAITS: Beside = { why: { code: "awaits_yes", says: "The card waits for a yes." } };
const NONE: Beside = { why: { code: "no_yes", says: "The card was let go on with no yes." } };
const ASKED: Beside = { why: { code: "asked", says: "An ask on the card is open." } };

/** A card's question for its reader, the ask for their yes to its brief, and a question of somebody else's. */
const WHEN: Partial<CardView> = { asks: [ask("k-2", "question", "When?")] };
const RIGHT: Partial<CardView> = { asks: [ask("k-3", "acceptance", "It is small.")] };
const WHOSE: Partial<CardView> = { asks: [ask("k-4", "question", "Why?", { to: "reporter" })] };

/** How a card stands, by what it holds and what the server says beside it, and the acts that its page is given. */
const GIVEN: readonly (readonly [string, Partial<CardView>, Beside, readonly string[]])[] = [
  ["waits to start", {}, {}, ["close", "comment", "pause", "takeOver"]],
  ["a person holds", { holder: STOPPED.holder }, {}, ["close", "comment", "handBack", "pause"]],
  ["is paused", { paused: STOPPED.paused }, {}, ["close", "comment", "resume", "takeOver"]],
  ["a tag holds", {}, HELD, ["close", "comment", "takeOver"]],
  ["nobody looked at yet", { role: "intake" }, {}, ["comment", "pause", "takeOver"]],
  ["waits for a yes", { role: "waiting_for_yes" }, {}, ["comment", "pause", "takeOver"]],
  [
    "waits for a yes, as the server says",
    { role: "waiting_for_yes" },
    AWAITS,
    ["accept", "comment", "pause", "takeOver"],
  ],
  ["has no yes", { role: "working" }, NONE, ["accept", "close", "comment", "pause", "takeOver"]],
  ["asks a question", WHEN, ASKED, ["answer", "close", "comment", "pause", "takeOver"]],
  [
    "asks for the yes to its brief",
    { ...RIGHT, role: "waiting_for_yes" },
    ASKED,
    ["accept", "askForChanges", "comment", "pause", "takeOver"],
  ],
  [
    "asks a question, and waits for a yes",
    { ...WHEN, role: "waiting_for_yes" },
    AWAITS,
    ["answer", "comment", "pause", "takeOver"],
  ],
  [
    "asks somebody else, and waits for a yes",
    { ...WHOSE, role: "waiting_for_yes" },
    AWAITS,
    ["comment", "pause", "takeOver"],
  ],
  ["is closed", CLOSED, SHUT, ["comment"]],
  ["is closed, and that a person held", { ...CLOSED, ...STOPPED }, SHUT, ["comment"]],
  [
    "is closed, and that the server tells as a person's",
    { ...CLOSED, ...STOPPED },
    TAKEN_OVER,
    ["comment", "handBack"],
  ],
];

/**
 * The page is given the acts that its piece takes as it stands, and no other.
 *
 * Scenario: a card is read as the app mounts its page, by somebody who may do everything, in each way that it stands.
 *
 * Expected behavior:
 * - one that nobody paused can be paused, but where the server says that a tag holds it, and one that is paused let go
 *   on; it can be taken over, or handed back where a person holds it;
 * - it can be closed, but where it waits for a yes, which ends by a no;
 * - one that is closed is handed back where the server tells it as a person's still, and is opened again by nobody;
 * - its question is answered, and its brief accepted, or changed, where it asks for that; and it is accepted too where
 *   it asks nobody anything and the server says that it waits for a yes or has none, whatever its role;
 * - words can be written on each, and no act restarts anything.
 */
test.for(GIVEN)("a piece that %s has the acts that it takes", async ([, holds, beside, acts]) => {
  const { port } = await read({ ...CARD, ...holds }, [CREATED], beside);

  expect(Object.keys(port.acts).toSorted()).toEqual(acts);
});

/** A piece that waits for a person's yes, by its card's role. */
const SHORT_OF_A_YES = ["intake", "waiting_for_yes"] as const;

/**
 * A piece that waits for its yes has nothing under More at a desk, and so no More there.
 *
 * Scenario: a card that nobody looked at yet, and one that waits for a yes, is read as the app mounts its page, and
 * drawn at a desk, and on a phone with its menu shut and open.
 *
 * Expected behavior:
 * - at a desk the head has Pause and Take over, and no More, since Close is not given;
 * - on a phone it has More, whose menu holds those two alone;
 * - where the server says that the piece waits for a yes, Accept stands before them in both, and by no role.
 */
test.for(SHORT_OF_A_YES)("a piece whose role is %s has no More at a desk", async (role) => {
  const [{ port }, awaits] = [
    await read({ ...CARD, role }, [CREATED]),
    await read({ ...CARD, role }, [CREATED], AWAITS),
  ];
  const presses = (width: "desk" | "phone", menu = false, from = port): string[] =>
    pressesOf(Body({ port: from, width, holding: still({ menu }) }));

  const rest = ["more", "Send"];
  expect(presses("desk")).toEqual(["Pause", "Take over", ...rest]);
  expect(presses("phone")).toEqual(["More", ...rest]);
  expect(presses("phone", true)).toEqual(["More", "Pause", "Take over", ...rest]);
  const [desk, phone] = [presses("desk", false, awaits.port), presses("phone", true, awaits.port)];
  expect(desk.filter((word) => !rest.includes(word))).toEqual(["Accept", "Pause", "Take over"]);
  expect(phone.slice(0, 4)).toEqual(["More", "Accept", "Pause", "Take over"]);
});

/** What the contract says of each endpoint: by its path, and then its method, what it asks of each way to sign in. */
interface Api {
  readonly paths: Readonly<
    Record<string, { readonly post?: { readonly security: readonly Record<string, string[]>[] } }>
  >;
}

/** Returns the permissions that the contract says a command to the card asks of whoever signed in, by where it was sent. */
function asksOf(to: string | undefined): readonly string[] {
  const contract = new URL("../../../../../contracts/api.json", import.meta.url);
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the contract is a document of OpenAPI, whose endpoints say this each
  const { paths } = JSON.parse(readFileSync(contract, "utf8")) as Api;
  const endpoint = paths[`/v1/orgs/{org}/cards/{card}/${to?.split("/").at(-1) ?? ""}`];
  return endpoint?.post?.security.flatMap((way) => way["sign-in"] ?? []) ?? [];
}

/** Each act that a piece takes, but for the answer to a question, which goes by whom that is put to; with a card that takes it as it stands, and what the server says of that. */
const TAKEN: readonly (readonly [keyof Acts, CardView, Beside])[] = [
  ["pause", CARD, {}],
  ["takeOver", CARD, {}],
  ["close", CARD, {}],
  ["comment", CARD, {}],
  ["accept", CARD, AWAITS],
  ["accept", { ...CARD, ...RIGHT }, ASKED],
  ["askForChanges", { ...CARD, ...RIGHT }, ASKED],
  ["resume", { ...CARD, ...STOPPED }, {}],
  ["handBack", { ...CARD, ...STOPPED }, {}],
];

/**
 * Whether the reader may take an act is said by the permission that the server asks for it.
 *
 * Scenario: each act is taken once, on a card that takes it. The card is then read by somebody who holds every
 * permission but the one that the contract says the act's command asks, and by somebody who holds that one alone.
 *
 * Expected behavior:
 * - the first may not take the act, and the second may, and the page names the role that the reader has.
 */
test.for(TAKEN)("%s is for whoever holds what its command asks", async ([act, card, beside]) => {
  const { port, asked } = await read(card, [CREATED], beside);
  await port.acts[act]?.("It is not needed");
  const asks = asksOf(asked.at(-1)?.to.split("?")[0]);
  const others = PERMISSION_VALUES.filter((one) => !asks.includes(one));
  const less = await read(card, [CREATED], { ...beside, may: { role: "viewer", holds: others } });
  const least = await read(card, [CREATED], { ...beside, may: { role: "viewer", holds: asks } });

  expect(asks).toHaveLength(1);
  expect([port, less.port, least.port].map(({ may: { holds } }) => holds[act])).toEqual([
    true,
    false,
    true,
  ]);
  expect(less.port.may.role).toBe("viewer");
});
