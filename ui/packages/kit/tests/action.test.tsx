// SPDX-License-Identifier: Apache-2.0
// The area `action` of the kit, held to the signed boards by its markup.
import type { ReactElement } from "react";
import { expect, test } from "vitest";

import {
  Button,
  Floats,
  LinkPress,
  LinkTo,
  Menu,
  MenuAct,
  Preview,
  PreviewActs,
  Side,
  Two,
} from "../src/action/index.ts";
import { LabelledLines } from "../src/field/index.ts";
import { boards, parts, changed, press, wired } from "./helpers/page.ts";

/** The words of the quiet buttons that the boards draw at a desk. */
const QUIET_AT_A_DESK = [
  "Pause",
  "Take over",
  "By the day they were made",
  "Send",
  "Ask for changes",
  "Resume",
  "Hand back",
  "Clear it",
  "Close it",
  "Reopen",
  "Cancel",
];

/** The words of the quiet buttons that they draw on a phone. */
const QUIET_ON_A_PHONE = [
  "By the day they were made",
  "Send",
  "Ask for changes",
  "Clear it",
  "Close it",
  "Reopen",
  "Cancel",
];

/**
 * Every button of the signed boards is the kit's, in its look and at its size.
 *
 * Scenario: each button that the seventeen boards draw is drawn with the kit: the quiet ones, the
 * person's answer, the act that stops, the filled one, and More with its menu shut and open.
 *
 * Expected behavior:
 * - the kit's buttons and the boards' are the same, and neither has one that the other lacks.
 */
test("every button is drawn as the signed boards draw it", () => {
  const drawn = parts([
    ...QUIET_AT_A_DESK.map((word) => (
      <Button key={word} look="quiet" size="small" onPress={press}>
        {word}
      </Button>
    )),
    ...QUIET_ON_A_PHONE.map((word) => (
      <Button key={word} look="quiet" onPress={press}>
        {word}
      </Button>
    )),
    ...["By the day they settled", "Accept"].flatMap((word) =>
      (["small", "regular"] as const).map((size) => (
        <Button key={word + size} look="person" size={size} onPress={press}>
          {word}
        </Button>
      )),
    ),
    ...(["small", "regular"] as const).flatMap((size) => [
      <Button key={`Send ${size}`} size={size} onPress={press}>
        Send
      </Button>,
      <Button key={`Close ${size}`} look="stop" size={size} onPress={press}>
        Close
      </Button>,
    ]),
    ...(["shut", "open"] as const).map((menu) => (
      <Button key={menu} look="quiet" size="small" menu={menu} onPress={press}>
        More
      </Button>
    )),
  ]);

  expect(drawn).toEqual(boards("k-button"));
});

/**
 * Every link of the signed boards is the kit's: a link where it goes somewhere, and a button drawn as
 * one where it acts where it stands.
 *
 * Scenario: each link of the boards is drawn with the kit, but the press that shows an agent's steps,
 * which stands only where an agent is at work: the sign-off holds those boards to their menu and their
 * second step alone.
 *
 * Expected behavior:
 * - the kit's links and the boards', as a page draws them, are the same, and neither has one that the
 *   other lacks.
 */
test("every link, and every press drawn as one, is drawn as the signed boards draw it", () => {
  const drawn = parts([
    <LinkTo key="insights" href="#page-project/insights">
      Insights
    </LinkTo>,
    <LinkTo key="platform" href="#page-project/platform">
      Platform
    </LinkTo>,
    <LinkTo key="storefront" href="#page-project/storefront">
      Storefront
    </LinkTo>,
    <LinkTo key="plan" href="#page-plan/PLT-7">
      Move to Postgres 17
    </LinkTo>,
    ...["more", "Checks", "Evidence"].map((word) => (
      <LinkPress key={word} text="shut" onPress={press}>
        {word}
      </LinkPress>
    )),
    ...(["shut", "open"] as const).map((menu) => (
      <LinkPress key={menu} textStyle="m" menu={menu} onPress={press}>
        More
      </LinkPress>
    )),
    <LinkPress key="earlier" textStyle="s" onPress={press}>
      earlier
    </LinkPress>,
  ]);

  expect(drawn).toEqual(boards("k-link", /Show its 7 steps/u));
});

/**
 * The control of two is drawn as the signed boards draw it, its tick on the pressed side alone.
 *
 * Scenario: the control "The work" is drawn, with Activity pressed and Trace open, as every board that
 * has one draws it.
 *
 * Expected behavior:
 * - the boards draw one control of two, and the kit's is the same.
 */
test("the control of two is drawn as the signed boards draw it", () => {
  const drawn = parts([
    <Two key="work" label="The work">
      <Side stands="pressed" onPress={press}>
        Activity
      </Side>
      <Side stands="open" onPress={press}>
        Trace
      </Side>
    </Two>,
  ]);

  expect(drawn).toEqual(boards("k-two"));
});

/** Returns the menu More, open, with these acts. */
function opened(acts: readonly string[]): ReactElement {
  return (
    <Menu label="More" onShut={press}>
      {acts.map((act, at) => (
        <MenuAct key={act} at={at} onPress={press}>
          {act}
        </MenuAct>
      ))}
    </Menu>
  );
}

/**
 * An open menu is drawn as the signed boards draw it, under its press, at both widths.
 *
 * Scenario: More is drawn open at a desk, with the two acts that the board has there, and on a phone,
 * where the press is drawn as a link and the menu holds four.
 *
 * Expected behavior:
 * - the boards draw two open menus, and the kit's are the same two.
 */
test("an open menu is drawn as the signed boards draw it", () => {
  const drawn = parts([
    <Floats key="desk">
      <Button look="quiet" size="small" menu="open" onPress={press}>
        More
      </Button>
      {opened(["Restart", "Close"])}
    </Floats>,
    <Floats key="phone">
      <LinkPress textStyle="m" menu="open" onPress={press}>
        More
      </LinkPress>
      {opened(["Pause", "Take over", "Restart", "Close"])}
    </Floats>,
  ]);

  expect(drawn).toHaveLength(2);
  expect(drawn).toEqual(boards("floats"));
});

/**
 * An act's second step is drawn as the signed boards draw it, at both widths.
 *
 * Scenario: the second step of Close is drawn with small buttons, as at a desk, and with regular ones,
 * as on a phone: what the act does, the field for a reason, then Close and Cancel.
 *
 * Expected behavior:
 * - the boards draw two second steps, and the kit's are the same two.
 */
test("the second step of an act is drawn as the signed boards draw it", () => {
  const drawn = parts(
    (["small", "regular"] as const).map((size) => (
      <Preview key={size} act="Close" says="Closing ends its agent's work; Reopen brings it back.">
        <LabelledLines id="close-why" label="Why, if you wish to say" value="" onChange={changed} />
        <PreviewActs>
          <Button look="stop" size={size} onPress={press}>
            Close
          </Button>
          <Button look="quiet" size={size} onPress={press}>
            Cancel
          </Button>
        </PreviewActs>
      </Preview>
    )),
  );

  expect(drawn).toHaveLength(2);
  expect(drawn).toEqual(boards("k-preview"));
});

/**
 * A press of each kind tells the page that drew it.
 *
 * Scenario: a button, a press drawn as a link and a side of a control of two are each given a function.
 *
 * Expected behavior:
 * - each hands that function, and no other, to the one element that is pressed.
 */
test("a button, a press drawn as a link and a side each tell of their press", () => {
  const all = [
    <Button key="button" onPress={press}>
      Send
    </Button>,
    <LinkPress key="link" onPress={press}>
      earlier
    </LinkPress>,
    <Side key="side" stands="open" onPress={press}>
      Trace
    </Side>,
  ].map((part) => wired(part, "onClick"));

  expect(all).toEqual([[press], [press], [press]]);
});
