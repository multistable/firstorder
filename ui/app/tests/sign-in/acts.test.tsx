// SPDX-License-Identifier: Apache-2.0
// What each press of sign-in does: one call of its port; and what its field and its form do.
import { expect, test } from "vitest";

import { Body } from "../../src/pages/sign-in/body.tsx";
import { type ActPlace, AT_FIRST, type Held } from "../../src/pages/sign-in/drawn.ts";
import {
  choosing,
  commandLine,
  firstSignIn,
  refused,
  signedOut,
} from "../../src/pages/sign-in/invented.ts";
import type { SignInPort } from "../../src/pages/sign-in/port.ts";
import { partsAs } from "../helpers/markup.ts";
import { kept, told } from "../helpers/page.tsx";
import { enter, press, pressesOf, write } from "../helpers/presses.ts";
import { still } from "../helpers/sign-in.tsx";

/** What was done to the page: the calls of the port, where each act was taken, and each change of what the page holds. */
interface Did {
  readonly calls: unknown[][];
  readonly taken: unknown[];
  readonly changes: unknown[];
}

/** Returns the port with each of its acts kept as it is called, and those calls. */
function watched<Port extends SignInPort>(
  port: Port,
): { readonly port: Port; readonly calls: unknown[][] } {
  const own = Object.entries(port).filter(([, given]) => typeof given === "function");
  const { acts, calls } = kept(Object.fromEntries(own));
  return { port: { ...port, ...acts }, calls };
}

/** Does something to a page that holds this, and returns what it did. */
function does(
  stands: SignInPort,
  something: (page: ReturnType<typeof Body>) => void,
  held: Held = AT_FIRST,
): Did {
  const { port, calls } = watched(stands);
  const { holding, taken, changes } = told<Held, ActPlace>(held);
  something(Body({ port, width: "desk", holding }));
  return { calls, taken: taken.map(([at]) => at), changes };
}

/** Takes a press of a page that holds this, and returns what it did. */
function take(stands: SignInPort, words: string, held?: Held): Did {
  return does(
    stands,
    (page) => {
      press(page, words);
    },
    held,
  );
}

/**
 * Each press of the page is one call of its port, its own.
 *
 * Scenario: each press of each state is taken once, Continue and Cancel with a name written in the field.
 *
 * Expected behavior:
 * - each state has the presses that its signed board draws, and the refused one has none, but a link;
 * - each press makes one call, of the act that its word names, taken in the one place that the page has;
 * - Continue gives the name as it was written, and none changes what the page holds.
 */
test("each press is its own call of the port", () => {
  const states = [signedOut, firstSignIn, choosing, refused, commandLine];
  const words = states.map((port) =>
    pressesOf(Body({ port, width: "desk", holding: told<Held, ActPlace>(AT_FIRST).holding })),
  );
  const written = { name: "Quillmoor" };
  const did = [
    take(signedOut, "Sign in"),
    take(firstSignIn, "Join"),
    take(choosing, "Continue", written),
    take(choosing, "Cancel", written),
    take(commandLine, "Sign in"),
  ];

  expect(words).toEqual([["Sign in"], ["Join"], ["Continue", "Cancel"], [], ["Sign in"]]);
  expect(did).toEqual(
    [[["signIn"]], [["join"]], [["goOn", "Quillmoor"]], [["cancel"]], [["signIn"]]].map(
      (calls) => ({ calls, taken: ["presses"], changes: [] }),
    ),
  );
});

/**
 * While the act of the page is sending, its mark stands in the place of its presses.
 *
 * Scenario: each state that has an act is drawn while it is sending.
 *
 * Expected behavior:
 * - none has a press, Cancel beside Continue among them, and each says the act and that it is sending, once.
 */
test("while the act is sending, its mark takes the place of the presses", () => {
  const sending = { at: "presses", act: "join" } as const;
  const pages = [signedOut, firstSignIn, choosing, commandLine].map((port) =>
    Body({ port, width: "desk", holding: still({ sending }) }),
  );

  expect(pages.map((page) => pressesOf(page))).toEqual([[], [], [], []]);
  expect(pages.map((page) => partsAs(page, "k-sent").map((lines) => lines.at(-1)))).toEqual(
    pages.map(() => ['"join\u00A0· sending"']),
  );
});

/**
 * The field keeps what is written in it, and Enter sends it as Continue does.
 *
 * Scenario: a name is written in the field; then Enter is pressed in it, with that name written.
 *
 * Expected behavior:
 * - what is written is what the page then holds, and it calls nothing;
 * - Enter makes the call that Continue makes, with that name, and the browser sends no form itself.
 */
test("a name is kept as it is written, and Enter goes on with it", () => {
  let isKept = false;
  const wrote = does(choosing, (page) => {
    write(page, "Quillmoor");
  });
  const entered = does(
    choosing,
    (page) => {
      isKept = enter(page);
    },
    { name: "Quillmoor" },
  );

  expect(wrote).toEqual({ calls: [], taken: [], changes: [[{ name: "Quillmoor" }]] });
  expect(entered).toEqual({ calls: [["goOn", "Quillmoor"]], taken: ["presses"], changes: [] });
  expect(isKept).toBe(true);
});
