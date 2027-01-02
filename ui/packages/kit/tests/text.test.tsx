// SPDX-License-Identifier: Apache-2.0
// The area `text` of the kit, held to the signed boards by its markup.
import { expect, test } from "vitest";

import {
  Caption,
  ComparedCode,
  Fact,
  Facts,
  Instant,
  LoneTitle,
  Paragraph,
  PieceKey,
  SectionHead,
  Title,
} from "../src/text/index.ts";
import { boards, parts } from "./helpers/page.ts";

/** The brief that a board draws whole. */
const BRIEF =
  "Give the account pages a dark theme that follows the phone's or the browser's own setting, with a switch on the account page. The checkout keeps its light theme. Done when every account page passes the contrast check in both themes.";

/** The titles that the boards draw at both widths. */
const TITLES = [
  "Why did Tuesday's refunds total drop?",
  "Fail the accounts store over and back",
  "A dark theme for the account pages",
  "Move the billing store",
  "Import the old orders",
];

/** The titles of the pages that stand alone, with no bar, which the boards draw alike at both widths. */
const LONE_TITLES = ["Sign in to quillmoor", "Join Quillmoor", "Sign in to another organisation"];

/**
 * Every title of the signed boards is the kit's, at a desk's width and at a phone's.
 *
 * Scenario: each title is drawn at both widths, and the one that was signed at a desk alone at that width.
 * Each title of a page that stands alone is drawn once.
 *
 * Expected behavior:
 * - the kit's titles at a desk are the boards', and so are those on a phone and those that stand alone.
 */
test("every title is drawn as the signed boards draw it", () => {
  const desk = parts(
    [...TITLES, "Alert when the lag passes a minute"].map((title) => (
      <Title key={title} width="desk">
        {title}
      </Title>
    )),
  );
  const phone = parts([
    ...TITLES.map((title) => (
      <Title key={title} width="phone">
        {title}
      </Title>
    )),
    ...LONE_TITLES.map((title) => <LoneTitle key={title}>{title}</LoneTitle>),
  ]);

  expect(desk).toEqual(boards("k-display-l"));
  expect(phone).toEqual(boards("k-display-m"));
});

/**
 * Every caption of the signed boards is the kit's, and so is every head of a section.
 *
 * Scenario: the four captions that the boards draw are drawn with the kit: Checks and Evidence, which
 * stand alone, and Needs you and Projects, which stand at the head of a section of Overview.
 *
 * Expected behavior:
 * - the kit's captions and the boards' are the same, and so are the two heads.
 */
test("every caption is drawn as the signed boards draw it", () => {
  const captions = ["Checks", "Evidence", "Needs you", "Projects"];

  expect(parts(captions.map((word) => <Caption key={word}>{word}</Caption>))).toEqual(
    boards("k-caption"),
  );
  expect(
    parts(captions.slice(2).map((word) => <SectionHead key={word}>{word}</SectionHead>)),
  ).toEqual(boards("head").filter((markup) => markup.includes("k-caption")));
});

/**
 * A paragraph is drawn as the signed boards draw it, in each form that they have.
 *
 * Scenario: six paragraphs of the boards are drawn: a state in the style that is read first, a reason
 * in the smaller one, a brief with the press that unfolds it, a whole brief, which that press names by
 * its id, what an act will do, in bold, and the one quiet word of a page that is not read yet.
 *
 * Expected behavior:
 * - each is among the paragraphs that the boards draw.
 */
test("a paragraph is drawn as the signed boards draw it", () => {
  const signed = new Set([...boards("now"), ...boards("note")]);
  const drawn = parts([
    <Paragraph key="reading" quiet>
      Reading
    </Paragraph>,
    <Paragraph key="state">Taken over by you</Paragraph>,
    <Paragraph key="reason" textStyle="s">
      It opened a connection to the production orders database, which its brief does not name.
    </Paragraph>,
    <Paragraph key="brief">
      Alert the on-call engineer when the replication lag passes a minute for five minutes running.{" "}
      <button className="k-link" type="button" aria-expanded={false}>
        more
      </button>
    </Paragraph>,
    <Paragraph key="whole" id="brief">
      {BRIEF}
    </Paragraph>,
    <Paragraph key="act">
      <b>{"Closing ends its agent's work; Reopen brings it back."}</b>
    </Paragraph>,
  ]);

  expect(drawn).toHaveLength(6);
  expect(drawn.filter((markup) => !signed.has(markup))).toEqual([]);
});

/**
 * Every run of facts of the signed boards is the kit's, each fact with its separator before it.
 *
 * Scenario: the run under the paused piece's title is drawn, and under that of a piece which a tag holds, with the
 * tag's id in the mono face; and that at the head of each of the three asks of a piece's page, whose first fact is
 * bold and whose second is muted. The asks of Overview are drawn whole in the test of an ask, and their runs with
 * them.
 *
 * Expected behavior:
 * - the kit's runs, in the element that holds each, are among what the boards draw;
 * - the boards draw no run beside those five, but for those of Overview's asks.
 */
test("every run of facts is drawn as the signed boards draw it", () => {
  const signed = boards("k-text-m", /class="note">your /u).filter((markup) =>
    markup.includes("data-facts"),
  );
  const drawn = parts([
    <Paragraph key="paused">
      <Facts>
        <Fact>Paused by you</Fact>
        <Fact>11:34</Fact>
      </Facts>
    </Paragraph>,
    <Paragraph key="held">
      <Facts>
        <Fact>
          {"Held by the tag "}
          <PieceKey>legal</PieceKey>
        </Fact>
        <Fact>Mira Okafor</Fact>
        <Fact>14:02</Fact>
      </Facts>
    </Paragraph>,
    ...[
      ["Your acceptance", "5\u00A0h\u00A015\u00A0min"],
      ["Your word", "4\u00A0h\u00A035\u00A0min"],
      ["Your answer", "15\u00A0min"],
    ].map(([asks, since]) => (
      <div key={asks} className="k-text-m">
        <Facts>
          <Fact>
            <b>{asks}</b>
          </Fact>
          <Fact>
            <span className="note">{since}</span>
          </Fact>
        </Facts>
      </div>
    )),
  ]);

  expect(drawn).toEqual(signed);
});

/**
 * A code that a person compares is drawn as the signed boards draw it.
 *
 * Scenario: the code that the command line shows is drawn.
 *
 * Expected behavior:
 * - it is the one paragraph in the large mono style that the boards draw.
 */
test("a code to compare is drawn as the signed boards draw it", () => {
  const signed = boards("k-mono-title").filter((markup) => markup.startsWith("<p"));

  expect(parts([<ComparedCode key="code" code="7K2M-9QXD" />])).toEqual(signed);
});

/**
 * An instant is drawn as the signed boards draw it, with or without a day, and empty where none is known.
 *
 * Scenario: an instant of today, one of another day and an empty one are drawn.
 *
 * Expected behavior:
 * - each of the three is among the instants that the boards draw.
 */
test("an instant is drawn as the signed boards draw it", () => {
  const signed = boards("k-mono-s");
  const drawn = parts(
    ["11:34", "2\u00A0Dec\u00A016:00", ""].map((at) => <Instant key={at}>{at}</Instant>),
  );

  expect(drawn).toHaveLength(3);
  expect(drawn.filter((markup) => !signed.includes(markup))).toEqual([]);
});
