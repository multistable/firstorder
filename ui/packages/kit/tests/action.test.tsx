// SPDX-License-Identifier: Apache-2.0
// The area `action` of the kit, held to the signed boards by its markup.
import type { ReactElement } from "react";
import { expect, test, vi } from "vitest";

import {
  Button,
  ButtonLink,
  Floats,
  LinkLine,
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
import { Mark } from "../src/state/index.ts";
import { PieceKey } from "../src/text/index.ts";
import { boards, parts, changed, press, pressed, wired } from "./helpers/page.ts";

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
  "Edit",
  "Link it",
  "Not this piece",
  "Try again",
  "Read it again",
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
  "Take over",
  "Edit",
  "Link it",
  "Not this piece",
  "Try again",
  "Read it again",
];

/** The words of the filled buttons that the boards draw at both widths. */
const FILLED = ["Send", "Sign in", "Join", "Continue"];

/** The words of the answers that are recommended, at a desk and on a phone. */
const PERSONS = ["By the day they settled", "Accept", "Sign off", "Raise to $250", "Pass on"];

/** The words of the answers that a board draws where the server is out of reach, each with its look where it is not. */
const OUT = [
  ["person", "Sign off"],
  ["quiet", "Ask for changes"],
  ["person", "Accept"],
  ["person", "Raise to $250"],
  ["quiet", "Take over"],
] as const;

/**
 * Every button of the signed boards is the kit's, in its look and at its size.
 *
 * Scenario: each button that the boards draw is drawn with the kit: the quiet ones, the person's answer,
 * the act that stops, the filled ones, the links that are drawn as one, and More with its menu shut and open.
 * Those that are out of reach are the next test's.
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
    ...PERSONS.flatMap((word) =>
      (["small", "regular"] as const).map((size) => (
        <Button key={word + size} look="person" size={size} onPress={press}>
          {word}
        </Button>
      )),
    ),
    ...FILLED.flatMap((word) =>
      (["small", "regular"] as const).map((size) => (
        <Button key={word + size} size={size} onPress={press}>
          {word}
        </Button>
      )),
    ),
    ...(["small", "regular"] as const).flatMap((size) => [
      <Button key={`Close ${size}`} look="stop" size={size} onPress={press}>
        Close
      </Button>,
      <ButtonLink key={`Back ${size}`} size={size} href="#page-sign-in/signed-out">
        Back to sign-in
      </ButtonLink>,
    ]),
    ...(["shut", "open"] as const).map((menu) => (
      <Button key={menu} look="quiet" size="small" menu={menu} onPress={press}>
        More
      </Button>
    )),
    <ButtonLink key="connect" href="#page-settings">
      Connect a repository
    </ButtonLink>,
  ]);

  expect(drawn).toEqual(boards("k-button", / disabled/u));
});

/**
 * An answer that cannot be sent, since the server is out of reach, is drawn as the signed boards draw it.
 *
 * Scenario: the answers of Overview's first three asks are drawn out of reach, small as at a desk and
 * regular as on a phone, some of them amber where they can be sent. Then the page is told of a press of one.
 *
 * Expected behavior:
 * - the kit's and the boards' are the same, each hatched, quiet and off;
 * - it tells of no press.
 */
test("an answer out of reach is drawn as the signed boards draw it, and takes no press", () => {
  const drawn = OUT.flatMap(([look, word]) =>
    (["small", "regular"] as const).map((size) => (
      <Button key={word + size} look={look} size={size} out onPress={press}>
        {word}
      </Button>
    )),
  );

  expect(parts(drawn)).toEqual(boards("k-out").filter((markup) => markup.includes("<button")));
  expect(new Set(wired(drawn, "onClick"))).toEqual(new Set([undefined]));
});

/**
 * Every link of the signed boards is the kit's: a link where it goes somewhere, and a button drawn as
 * one where it acts where it stands.
 *
 * Scenario: each link of the boards is drawn with the kit, and each press, that of an agent's steps among
 * them, which holds a chevron and no words.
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
    <LinkTo key="another" href="#page-sign-in/choosing">
      Another organisation
    </LinkTo>,
    ...["PLT-29", "PLT-46", "INS-12", "STO-20"].map((piece) => (
      <LinkTo key={piece} href={`#page-piece/${piece}`}>
        <PieceKey>{piece}</PieceKey>
      </LinkTo>
    )),
    ...["Show fewer", "Hide them"].map((word) => (
      <LinkPress key={word} text="open" onPress={press}>
        {word}
      </LinkPress>
    )),
    ...["more", "Checks", "Evidence", "and 3 more", "Show them"].map((word) => (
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
    <LinkPress key="steps" text="shut" label="Show its 7 steps" onPress={press}>
      <Mark shape="chevron" tone="settled" size="small" />
    </LinkPress>,
  ]);

  expect(drawn).toEqual(boards("k-link"));
});

/**
 * A line of its own that holds a link is drawn as the signed boards draw it.
 *
 * Scenario: the line under sign-in's button is drawn, which leads to another organisation.
 *
 * Expected behavior:
 * - it is the one line in the smaller style that the boards draw with that link in it.
 */
test("a line that holds a link is drawn as the signed boards draw it", () => {
  const drawn = parts([
    <LinkLine key="another">
      <LinkTo href="#page-sign-in/choosing">Another organisation</LinkTo>
    </LinkLine>,
  ]);

  expect(drawn).toEqual(boards("k-text-s").filter((line) => line.includes("Another organisation")));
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

/** Returns the menu More, open, with these acts: each as it can be taken, or off since the reader's role does not hold it, where the menu of a desk is wide. */
function opened(acts: readonly string[], off: boolean, wide = false): ReactElement {
  return (
    <Menu label="More" wide={wide}>
      {acts.map((act, at) => (
        <MenuAct
          key={act}
          at={at}
          off={off ? `Your role, member, does not hold ${act.toLowerCase()}.` : undefined}
          onPress={press}
        >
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
 * where the press is drawn as a link and the menu holds four; each for a reader who may take every act, and for
 * one who may take none.
 *
 * Expected behavior:
 * - the boards draw four open menus, and the kit's are the same four.
 */
test("an open menu is drawn as the signed boards draw it", () => {
  const drawn = parts(
    [false, true].flatMap((off) => [
      <Floats key={`desk ${String(off)}`} onShut={press}>
        <Button look="quiet" size="small" menu="open" onPress={press}>
          More
        </Button>
        {opened(["Restart", "Close"], off, off)}
      </Floats>,
      <Floats key={`phone ${String(off)}`} onShut={press}>
        <LinkPress textStyle="m" menu="open" onPress={press}>
          More
        </LinkPress>
        {opened(["Pause", "Take over", "Restart", "Close"], off)}
      </Floats>,
    ]),
  );

  expect(drawn).toHaveLength(4);
  expect(drawn).toEqual(boards("floats"));
});

/** What stands for an element of the browser's, as far as the menu reads one. */
interface Stand {
  readonly ownerDocument: { activeElement: Stand | undefined };
  readonly closest: () => Stand;
  readonly contains: (other: Stand | undefined) => boolean;
  readonly querySelector: () => Stand;
  readonly focus: () => void;
}

/**
 * Returns what stands for a page in the browser: a menu's press, an act of it, what holds the two, and a
 * button beyond them, with the document that says which of them has the focus.
 */
function page(): Readonly<Record<"floats" | "more" | "act" | "beyond", Stand>> {
  const ownerDocument: Stand["ownerDocument"] = { activeElement: undefined };
  const stand = (): Stand => {
    const made: Stand = {
      ownerDocument,
      closest: () => floats,
      contains: (other) => other === more || other === act,
      querySelector: () => more,
      focus: () => {
        ownerDocument.activeElement = made;
      },
    };
    return made;
  };
  const [floats, more, act, beyond] = [stand(), stand(), stand(), stand()];
  return { floats, more, act, beyond };
}

/**
 * An open menu is left by Esc, from an act of it and from its press.
 *
 * Scenario: Esc goes down with the focus on an act, and with the focus on More, where Shift and Tab from
 * the first act takes it; then another key does, and then Esc where the menu is shut.
 *
 * Expected behavior:
 * - Esc shuts the open menu from either, and the focus is on More;
 * - another key does not shut it, and Esc does nothing where no menu is open.
 */
test("Esc shuts an open menu from an act and from its press", () => {
  const { floats, more, act } = page();
  const open = <Floats onShut={press}>More</Floats>;
  const shut = <Floats onShut={undefined}>More</Floats>;
  const said = [
    { part: open, from: act, key: "Escape" },
    { part: open, from: more, key: "Escape" },
    { part: open, from: act, key: "a" },
    { part: shut, from: act, key: "Escape" },
  ].map(({ part, from, key }) => {
    from.focus();
    const event = { key, target: from, currentTarget: floats, preventDefault: vi.fn<() => void>() };
    const shuts = pressed(part, "onKeyDown", event);
    return { shuts, onMore: more.ownerDocument.activeElement === more };
  });

  expect(said).toEqual([
    { shuts: [true], onMore: true },
    { shuts: [true], onMore: true },
    { shuts: [false], onMore: false },
    { shuts: [false], onMore: false },
  ]);
});

/**
 * An open menu shuts as the focus leaves it and its press, and stays open as the window loses the focus.
 *
 * Scenario: the focus goes from an act to More, as Shift and Tab takes it, and from there to a button
 * before it; from an act to a button beyond; and from More to nothing, as a pointer that goes down
 * beside them takes it. Then the window loses the focus, which its document's active element keeps.
 *
 * Expected behavior:
 * - the menu stays open while the focus is on More, and shuts as it goes anywhere else;
 * - it stays open where the window lost the focus, from an act and from More.
 */
test("an open menu shuts as the focus leaves it and its press, and not as the window loses it", () => {
  const { floats, more, act, beyond } = page();
  const said = [
    { from: act, to: more, active: undefined },
    { from: more, to: beyond, active: undefined },
    { from: act, to: beyond, active: undefined },
    { from: more, to: undefined, active: undefined },
    { from: act, to: undefined, active: act },
    { from: more, to: undefined, active: more },
  ].flatMap(({ from, to, active }) => {
    floats.ownerDocument.activeElement = active;
    const event = { target: from, relatedTarget: to, currentTarget: floats };
    return pressed(<Floats onShut={press}>More</Floats>, "onBlur", event);
  });

  expect(said).toEqual([false, true, true, true, false, false]);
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
 * Scenario: a button, a press drawn as a link and a side of a control of two are each given a function;
 * and so is an act of a menu, which is then pressed.
 *
 * Expected behavior:
 * - each hands that function, and no other, to the one element that is pressed;
 * - but the act, which calls it itself, once the focus is back on the press that opened its menu.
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
  const { more, act } = page();
  const event = { currentTarget: act, preventDefault: vi.fn<() => void>() };
  const taken = pressed(
    <MenuAct at={0} onPress={press}>
      Restart
    </MenuAct>,
    "onClick",
    event,
  );

  expect(all).toEqual([[press], [press], [press]]);
  expect(taken).toEqual([true]);
  expect(more.ownerDocument.activeElement).toBe(more);
});
