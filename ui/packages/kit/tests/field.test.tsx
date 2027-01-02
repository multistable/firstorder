// SPDX-License-Identifier: Apache-2.0
// The area `field` of the kit, held to the signed boards by its markup.
import { expect, test } from "vitest";

import { Help, KeyCap, LabelledLine, LabelledLines, Lines } from "../src/field/index.ts";
import { boards, parts, changed, wired } from "./helpers/page.ts";

/**
 * Every field of the signed boards is the kit's.
 *
 * Scenario: the field of a comment is drawn for each of the six pieces that the boards draw, and for one of them
 * off too; and the field for a reason and the one for an organisation's name, each under its label.
 *
 * Expected behavior:
 * - the kit's fields and the boards' are the same, and neither has one that the other lacks.
 */
test("every field is drawn as the signed boards draw it", () => {
  const drawn = parts([
    ...["INS-12", "PLT-30", "STO-21", "PLT-28", "PLT-32", "STO-19"].map((piece) => (
      <Lines key={piece} label={`Comment on ${piece}`} value="" onChange={changed} />
    )),
    <Lines key="off" label="Comment on PLT-28" off value="" onChange={changed} />,
    <LabelledLines
      key="why"
      id="close-why"
      label="Why, if you wish to say"
      value=""
      onChange={changed}
    />,
    <LabelledLine key="organisation" id="organisation" label="Name" value="" onChange={changed} />,
  ]);

  expect(drawn).toEqual(boards("k-field"));
});

/**
 * Every line of help beside a field is the kit's, the empty one among them.
 *
 * Scenario: each line of help that the boards draw is drawn with the kit.
 *
 * Expected behavior:
 * - the kit's lines and the boards' are the same, and neither has one that the other lacks.
 */
test("every line of help is drawn as the signed boards draw it", () => {
  const drawn = parts(
    [
      "",
      "Your words reach the agent when it next works.",
      "Your words reach the agent when it starts.",
      "Your words reach the agent when it resumes.",
      "Your words reach the agent when you hand it back.",
      "Your words reach the agent when it is cleared.",
      "Your words reach the agent when nothing holds it.",
      "Your role, member, does not hold comment.",
      "Your words reach the agent before it acts again.",
    ].map((says) => <Help key={says}>{says}</Help>),
  );

  expect(drawn).toEqual(boards("k-field-help"));
});

/**
 * The key cap is drawn as the signed boards draw it.
 *
 * Scenario: the cap of Search's keys is drawn, which is the one that the boards have.
 *
 * Expected behavior:
 * - the kit's cap and the boards' are the same.
 */
test("the key cap is drawn as the signed boards draw it", () => {
  expect(parts([<KeyCap key="search">⌘K</KeyCap>])).toEqual(boards("k-kbd"));
});

/**
 * A field holds what the page gives it, and tells the page of each change.
 *
 * Scenario: a field with no drawn label, a labelled one and one of a single line are each given words
 * and a function.
 *
 * Expected behavior:
 * - each hands the words and the function to its one field.
 */
test("a field holds its words and tells of a change", () => {
  const all = [
    <Lines key="lines" label="Comment on INS-12" value="By the day" onChange={changed} />,
    <LabelledLines key="labelled" id="why" label="Why" value="By the day" onChange={changed} />,
    <LabelledLine key="line" id="name" label="Name" value="By the day" onChange={changed} />,
  ];

  expect(all.map((part) => [wired(part, "value"), wired(part, "onChange")])).toEqual([
    [["By the day"], [changed]],
    [["By the day"], [changed]],
    [["By the day"], [changed]],
  ]);
});
