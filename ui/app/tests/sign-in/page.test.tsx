// SPDX-License-Identifier: Apache-2.0
// Sign-in, held by its markup to its signed boards, as the list of departures has a page draw them, and
// what the page draws where no signed board says it.
import { expect, test } from "vitest";

import {
  choosing,
  commandLine,
  firstSignIn,
  refused,
  refusedAway,
  refusedBusy,
  refusedByBug,
  signedOut,
} from "../../src/pages/sign-in/invented.ts";
import { boardAt, pageAs, partsAs, wordsOf } from "../helpers/markup.ts";
import { LIGHT } from "../helpers/page.tsx";
import { grounded, still } from "../helpers/sign-in.tsx";

/** Each state that was signed at both widths, by its board. */
const STATES = [
  ["sign-in-10-signed-out", signedOut],
  ["sign-in-12-first-sign-in", firstSignIn],
  ["sign-in-14-choosing", choosing],
  ["sign-in-16-refused", refused],
] as const;

/** Each state that was signed at a desk alone, by its board. */
const AT_A_DESK = [
  ["sign-in-18-command-line", commandLine],
  ["sign-in-20-away", refusedAway],
  ["sign-in-22-busy", refusedBusy],
  ["sign-in-24-bug", refusedByBug],
] as const;

/**
 * Each state of sign-in is drawn as its signed board draws it, at both widths.
 *
 * Scenario: each of the four states that were signed at a desk and on a phone is drawn from the data of
 * its board, at both widths, in light.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other.
 */
test.for(STATES)("%s is drawn as its signed board draws it", ([board, port]) => {
  expect(pageAs(grounded(port, LIGHT.desk))).toEqual(boardAt(board, 1440));
  expect(pageAs(grounded(port, LIGHT.phone))).toEqual(boardAt(board, 390));
});

/**
 * The state that was signed in dark too is drawn in dark as its boards there draw it.
 *
 * Scenario: the page of whoever is signed out is drawn in dark, at both widths.
 *
 * Expected behavior:
 * - the page has every element and every text of the dark board, in its order, and no other, its theme
 *   among them.
 */
test("the signed-out page is drawn in dark as its signed boards draw it", () => {
  const board = "sign-in-10-signed-out";

  const desk = pageAs(grounded(signedOut, { width: "desk", theme: "dark" }));
  const phone = pageAs(grounded(signedOut, { width: "phone", theme: "dark" }));

  expect(desk).toEqual(boardAt(board, 1440, "dark"));
  expect(phone).toEqual(boardAt(board, 390, "dark"));
  expect(desk[0]).toContain("data-theme=dark");
});

/**
 * Each state that was signed at a desk alone is drawn there as its signed board draws it.
 *
 * Scenario: the page by which a command line asks to act as a person is drawn, and that of each refusal
 * but `not_signed_in`.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other.
 */
test.for(AT_A_DESK)("%s is drawn at a desk as its signed board draws it", ([board, port]) => {
  expect(pageAs(grounded(port))).toEqual(boardAt(board, 1440));
});

/**
 * Where it is not known who invited a person, the page says no word of it.
 *
 * Scenario: a first sign-in is drawn from a port that does not know who invited.
 *
 * Expected behavior:
 * - the page is the signed board's, but for the one sentence that says who invited and as what.
 */
test("a first sign-in says no word of an invitation that it does not know", () => {
  const sentence = '"Mira Okafor invited you as an engineer."';
  const board = boardAt("sign-in-12-first-sign-in", 1440);
  const stands = board.indexOf(sentence) - 1;

  expect(board.slice(stands, stands + 2)).toEqual(["p .k-text-m .now", sentence]);
  expect(pageAs(grounded({ ...firstSignIn, invited: undefined }))).toEqual(
    board.toSpliced(stands, 2),
  );
});

/**
 * Whoever came to choose from nowhere has nowhere to go back to, and the page offers no Cancel.
 *
 * Scenario: the page to choose an organisation is drawn from a port with no act for Cancel.
 *
 * Expected behavior:
 * - the page is the signed board's, but for that press.
 */
test("choosing has no Cancel for one who came from nowhere", () => {
  const press = ["button .k-button .k-button--quiet .k-button--small type=button", '"Cancel"'];
  const board = boardAt("sign-in-14-choosing", 1440);

  expect(board.slice(-3, -1)).toEqual(press);
  expect(pageAs(grounded({ kind: "choosing", goOn: choosing.goOn }))).toEqual(
    board.toSpliced(-3, 2),
  );
});

/** What the page says of each refusal that names no organisation. */
const SAID = {
  away: "You were not signed in, because the service that checks who you are does not answer as it should. Try again later. If it goes on, tell whoever runs this program.",
  busy: "You were not signed in, because the database did not answer. Try again in a minute.",
  bug: "You were not signed in, because of a fault in the program. Try again. If it goes on, tell whoever runs it.",
} as const;

/**
 * Whoever was not signed in reads that they were not, what to do next, and the way back.
 *
 * Scenario: the page is drawn for each of the server's four refusals, with the organisation that was tried,
 * then with none, as where what was given is no organisation's id.
 *
 * Expected behavior:
 * - of `not_signed_in` the page names the organisation that was tried, or has the person see that its name
 *   is right where none is known; and it says of neither which case it was;
 * - of each other refusal it says one thing, whichever organisation was tried;
 * - each has the way back under it, and says nothing else.
 */
test("each refusal says its own sentence, and the way back", () => {
  const why = (["not_signed_in", "away", "busy", "bug"] as const).flatMap((refusal) =>
    [refused.organisation, undefined].map((organisation) =>
      wordsOf(grounded({ ...refused, refusal, organisation })),
    ),
  );

  expect(why).toEqual(
    [
      "You were not signed in to northgate. Start again, from your invitation's link if you have one. If it goes on, ask an admin of northgate.",
      "You were not signed in. See that the organisation's name is right, and start again, from your invitation's link if you have one. If it goes on, ask an admin of the organisation.",
      SAID.away,
      SAID.away,
      SAID.busy,
      SAID.busy,
      SAID.bug,
      SAID.bug,
    ].map((sentence) => `${sentence} Back to sign-in`),
  );
});

/**
 * A refusal of the page's act stands under its press, and says what the server wrote and no word of the
 * page's.
 *
 * Scenario: each state that has an act is drawn with a refusal of it.
 *
 * Expected behavior:
 * - each page holds one alert more than the page without it, whose words are the refusal's own;
 * - it stands right after the row of the press that was refused.
 */
test("a refusal stands under the press that was refused", () => {
  const holding = still({
    at: "presses",
    refused: { message: "Nothing answered the call.", code: "busy" },
  });

  const alerts = [signedOut, firstSignIn, choosing, commandLine].map((port) => {
    const page = pageAs(grounded(port, LIGHT.desk, holding));
    const alert = partsAs(grounded(port, LIGHT.desk, holding), "k-problem").flat();
    const stands = page.indexOf("div role=alert");
    return {
      words: alert.filter((line) => line.startsWith('"')),
      before: page[stands - 1],
      rest: page.toSpliced(stands, alert.length + 1),
    };
  });

  expect(alerts).toEqual(
    (
      [
        [signedOut, '"Sign in"'],
        [firstSignIn, '"Join"'],
        [choosing, '"Cancel"'],
        [commandLine, '"Sign in"'],
      ] as const
    ).map(([port, before]) => ({
      words: ['"Nothing answered the call."', '"busy"'],
      before,
      rest: pageAs(grounded(port)),
    })),
  );
});
