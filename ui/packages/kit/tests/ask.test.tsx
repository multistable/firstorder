// SPDX-License-Identifier: Apache-2.0
// The area `ask` of the kit, held to the signed boards by its markup.
import { Fragment, type ReactElement, type ReactNode } from "react";
import { expect, test } from "vitest";

import { Button, LinkPress, Sent } from "../src/action/index.ts";
import { Ask, Asks, type Thing } from "../src/ask/index.ts";
import { type RefusalDrawn, RefusalLine } from "../src/refusal/index.ts";
import type { Width } from "../src/text/index.ts";
import { boards, parts, press } from "./helpers/page.ts";

/** What waits for a person on a piece's boards: what it wants, how long it has waited, its words, and each answer with its look. */
const ASKS = [
  [
    "Your answer",
    "15\u00A0min",
    "Count the refunds by the day they settled, or by the day they were made?",
    [
      ["person", "By the day they settled"],
      ["quiet", "By the day they were made"],
    ],
  ],
  [
    "Your acceptance",
    "5\u00A0h\u00A015\u00A0min",
    "It is small, it touches the account pages alone, and the kit's tokens already carry a dark theme.",
    [
      ["person", "Accept"],
      ["quiet", "Ask for changes"],
    ],
  ],
  [
    "Your word",
    "4\u00A0h\u00A035\u00A0min",
    "It opened a connection to the production orders database, which its brief does not name.",
    [
      ["quiet", "Clear it"],
      ["quiet", "Close it"],
    ],
  ],
] as const;

/** The sizes of an answer's button, at a desk and on a phone. */
const SIZES = ["small", "regular"] as const;

/** Returns one of them in its list, with its buttons at a size, and with what it also says, where it does. */
function ofAPiece(
  [wants, waited, says, answers]: (typeof ASKS)[number],
  size: (typeof SIZES)[number],
  also?: ReactElement,
): ReactElement {
  return (
    <Asks key={`${wants} ${size} ${String(also?.key)}`}>
      <Ask wants={wants} waited={waited} says={says} also={also}>
        {answers.map(([look, word]) => (
          <Button key={word} look={look} size={size} onPress={press}>
            {word}
          </Button>
        ))}
      </Ask>
    </Asks>
  );
}

/** What the ask for a yes also says of a brief that hides characters, with its press as they are not shown, and as they are. */
const HIDES = (
  [
    ["shut", "Show them"],
    ["open", "Hide them"],
  ] as const
).map(([text, word]) => (
  <Fragment key={text}>
    {"The brief holds 3 characters that do not show. "}
    <LinkPress text={text} onPress={press}>
      {word}
    </LinkPress>
  </Fragment>
));

/** Returns a piece of the boards, as an ask of Overview is about it. */
function piece(key: string, title: string): Thing {
  return { kind: "piece", key, title, href: `#page-piece/${key}` };
}

/** What waits for the reader of Overview, the oldest first: what it is about, what it wants, how long it has waited, its words, and each answer with its look. */
const OF_OVERVIEW = [
  [
    piece("PLT-29", "Read the pool's limits from the new config"),
    "your sign-off",
    "2\u00A0h\u00A05\u00A0min",
    "Its checks passed in both repositories and the review found nothing.",
    [
      ["person", "Sign off"],
      ["quiet", "Ask for changes"],
    ],
  ],
  [
    { kind: "plan", title: "Move to Postgres 17", revision: 4, href: "#page-plan/PLT-7" },
    "your acceptance",
    "40\u00A0min",
    "The suite ran clean on 17, so PLT-33's fallback guards nothing that the tests have not shown.",
    [
      ["person", "Accept"],
      ["quiet", "Ask for changes"],
    ],
  ],
  [
    piece("PLT-46", "Raise the queue's worker count"),
    "your word on its budget",
    "25\u00A0min",
    "It is one check away from landing.",
    [
      ["person", "Raise to $250"],
      ["quiet", "Take over"],
    ],
  ],
  [
    piece("INS-12", "Why did Tuesday's refunds total drop?"),
    "your answer",
    "15\u00A0min",
    "Count the refunds by the day they settled, or by the day they were made?",
    [
      ["person", "By the day they settled"],
      ["quiet", "By the day they were made"],
    ],
  ],
  [
    piece("STO-20", "The order email shows the wrong currency"),
    "your answer",
    "10\u00A0min",
    "They say the cause and that the fix lands today, and quote no record.",
    [
      ["person", "Pass on"],
      ["quiet", "Edit"],
    ],
  ],
  [
    piece("PLT-29", "Read the pool's limits from the new config"),
    "your answer",
    "8\u00A0min",
    "Jun Hale's web #233 names this piece and touches a path that its brief does not expect: is it this piece's?",
    [
      ["quiet", "Link it"],
      ["quiet", "Not this piece"],
    ],
  ],
] as const;

/** How long each of the first three has waited where the server is out of reach. */
const OUT = ["2\u00A0h\u00A011\u00A0min", "46\u00A0min", "31\u00A0min"] as const;

/** The refusal of the first of them where its answer came too late. */
const TOO_LATE: RefusalDrawn = {
  message: "The piece moved on before your answer arrived.",
  code: "stale",
};

/** How the board draws the asks that differs from the ordinary day: how long each has waited where the server is `out` of reach; that the answer to the first is on its way; or that it was refused, as it came too late. */
interface Otherwise {
  readonly out?: readonly string[];
  readonly first?: "sending" | "late";
}

/** Returns the first asks of Overview at a width, as many as are told, as the ordinary day has them or otherwise. */
function needsYou(width: Width, many: number, { out = [], first }: Otherwise = {}): ReactElement {
  const late = first === "late";
  return (
    <Asks key={`${width} ${String(many)} ${String(out.length)} ${String(first)}`} id="needs-you">
      {OF_OVERVIEW.slice(0, many).map(([thing, wants, waited, says, answers], at) => (
        <Ask
          key={says}
          thing={thing}
          width={width}
          wants={wants}
          waited={out[at] ?? waited}
          out={out.length > 0}
          says={says}
          refused={late && at === 0 ? TOO_LATE : undefined}
          over={late && at === 0}
        >
          {first === "sending" && at === 0 ? (
            <Sent act="sign-off" />
          ) : (
            (late && at === 0 ? ([["quiet", "Read it again"]] as const) : answers).map(
              ([look, word]) => (
                <Button
                  key={word}
                  look={look}
                  size={width === "desk" ? "small" : "regular"}
                  out={out.length > 0}
                  onPress={press}
                >
                  {word}
                </Button>
              ),
            )
          )}
        </Ask>
      ))}
    </Asks>
  );
}

/**
 * The two states of an answer, each with the one text of its boards that no page draws so, with what the kit
 * draws in its place, and with the widths that it has a signed board of: the words of a mark, with a space that
 * does not break before their dot, as on the design system's own board of it; and nothing for what to do next,
 * which the server writes for a program.
 */
const OF_AN_ANSWER = [
  ["on its way", "sending", "sign-off · sending", "sign-off&nbsp;· sending", ["desk"]],
  ["refused", "late", " Its question has changed.", "", ["desk", "phone"]],
] as const;

/**
 * Every item of the signed boards that waits for a person is the kit's.
 *
 * Scenario: the question, the acceptance and the word that a piece's boards ask of their reader are drawn,
 * each with its two answers, small as at a desk and regular as on a phone; and the acceptance of a brief that
 * hides characters, as they are not shown and as they are. Then the asks of Overview's reader are drawn at both widths, each with the thing that it is about: the first three, all six, and
 * the first three where the server is out of reach. Those where an answer is on its way or was refused are
 * the next test's.
 *
 * Expected behavior:
 * - the kit's sixteen lists and the boards' are the same, and neither has one that the other lacks.
 */
test("every ask is drawn as the signed boards draw it", () => {
  const drawn = parts([
    ...SIZES.flatMap((size) => ASKS.map((ask) => ofAPiece(ask, size))),
    ...SIZES.flatMap((size) => HIDES.map((also) => ofAPiece(ASKS[1], size, also))),
    ...(["desk", "phone"] as const).flatMap((width) => [
      needsYou(width, 3),
      needsYou(width, 6),
      needsYou(width, 3, { out: OUT }),
    ]),
  ]);

  expect(drawn).toHaveLength(16);
  expect(drawn).toEqual(
    boards("k-items", new RegExp(OF_AN_ANSWER.map(([, , signed]) => signed).join("|"), "u")),
  );
});

/**
 * An ask whose answer is on its way, or was refused, is drawn as the signed boards draw it, but for one text.
 *
 * Scenario: the first three asks of Overview's reader are drawn at a desk, where the answer to the first is
 * sending; and at both widths, where it was refused and the ask is over, with the press that reads it again.
 *
 * Expected behavior:
 * - the kit's lists are those of the boards of that answer, but for the text that the page draws otherwise, and
 *   but that a refusal is an alert, so that a screen reader says it as it comes.
 */
test.for(OF_AN_ANSWER)(
  "an ask whose answer is %s is drawn as the signed boards draw it, but for one text",
  ([, first, signed, built, widths]) => {
    const drawn = parts(widths.map((width) => needsYou(width, 3, { first })));
    const drawnSo = boards("k-items").filter((markup) => markup.includes(signed));

    expect(drawn).toHaveLength(widths.length);
    expect(drawn.map((markup) => markup.replace(' role="alert"', ""))).toEqual(
      drawnSo.map((markup) => markup.replace(signed, built)),
    );
  },
);

/** Returns an ask about a thing, as it is drawn on a phone, with what it holds for its answers. */
function about(thing: Thing, answers: ReactNode = "Link it"): string {
  return parts([
    <Ask key="ask" thing={thing} width="phone" wants="your answer" waited="8 min" says="Is it?">
      {answers}
    </Ask>,
  ]).join("");
}

/**
 * An ask about a thing with no page to lead to, and one that takes no answer here, are drawn without either.
 *
 * Scenario: an ask about a piece and one about a plan are drawn with an address and with none; and the first
 * with a press, and with nothing to press.
 *
 * Expected behavior:
 * - with no address each is as it was with one, but that the piece's key, or the plan's title, is no link;
 * - with nothing to press it is as it was, but that no room is kept for a press.
 */
test("an ask has no link where its thing has no page, and no room for a press where it takes none", () => {
  const limits = { kind: "piece", key: "PLT-29", title: "Read the pool's limits" } as const;
  const postgres = { kind: "plan", title: "Move to Postgres 17", revision: 4 } as const;

  expect([about(limits), about(postgres)]).toEqual(
    [limits, postgres].map((thing) =>
      about({ ...thing, href: "#there" }).replaceAll(/<a [^>]*>|<\/a>/gu, ""),
    ),
  );
  expect(about(limits, null)).toBe(
    about(limits).replace('<div class="k-item-acts">Link it</div>', ""),
  );
});

/** The refusal of an answer that came too late. */
const LATE = { message: "The ask is settled already.", code: "already_settled" };

/** Returns an ask whose answer was refused so, or was not, that is over or not, and that says something besides its question or nothing. */
function asking(refused?: typeof LATE, over = false, also?: string): string {
  return parts([
    <Ask
      key="ask"
      wants="Your answer"
      waited="8 min"
      says="By day?"
      also={also}
      refused={refused}
      over={over}
    >
      By day
    </Ask>,
  ]).join("");
}

/**
 * The refusal of an answer stands beneath the line of its question, and in its place once the ask is over.
 *
 * Scenario: an ask is drawn as its answer was not refused; as it was, and another may be given; and as it was,
 * since the ask takes no answer any more.
 *
 * Expected behavior:
 * - the second is the first with the refusal's line after that of the question;
 * - the third is the first with the refusal's line in the place of that of the question.
 */
test("the refusal of an answer stands beneath its question, or in its place once the ask is over", () => {
  const question = '<p class="k-text-s now">By day?</p>';
  const refusal = parts([<RefusalLine key="refusal" refused={LATE} />]).join("");

  expect(asking()).toContain(question);
  expect(asking(LATE)).toBe(asking().replace(question, question + refusal));
  expect(asking(LATE, true)).toBe(asking().replace(question, refusal));
});

/** An ask that says nothing besides its question, as the kit drew one before an ask could say more. */
const PLAIN = [
  '<li class="k-item"><svg aria-hidden="true" class="k-mark k-tone-person" viewBox="0 0 16 16">',
  '<path class="d" d="M8 1.2 L14.8 8 L8 14.8 L1.2 8 Z"></path></svg>',
  '<div class="k-item-body"><div class="k-text-m"><span data-facts=""><span>',
  '<span><span aria-hidden="true" data-sep="">·</span><span><b>Your answer</b></span></span>',
  '<span><span aria-hidden="true" data-sep="">·</span><span><span class="note">8 min</span></span></span>',
  '</span></span></div><p class="k-text-s now">By day?</p></div>',
  '<div class="k-item-acts">By day</div></li>',
].join("");

/**
 * What a reader is also to know before they answer is a paragraph after the question, and an ask that says
 * nothing of the kind is drawn with no trace of it.
 *
 * Scenario: an ask is drawn with such words and with none; and with them once its answer was refused, while
 * another may be given, and once it takes none any more.
 *
 * Expected behavior:
 * - with none the markup is, to the letter, what the kit gave before an ask could say more;
 * - with them it is that with one paragraph more, after the question and in its type;
 * - a refusal stands beneath them, and they stay where it has the question's place.
 */
test("what an ask also says is a paragraph after its question, and leaves no trace where it says none", () => {
  const question = '<p class="k-text-s now">By day?</p>';
  const more = '<p class="k-text-s now">A day is in UTC.</p>';
  const refusal = parts([<RefusalLine key="refusal" refused={LATE} />]).join("");
  const says = "A day is in UTC.";

  expect(asking()).toBe(PLAIN);
  expect(asking(undefined, false, says)).toBe(PLAIN.replace(question, question + more));
  expect(asking(LATE, false, says)).toBe(PLAIN.replace(question, question + more + refusal));
  expect(asking(LATE, true, says)).toBe(PLAIN.replace(question, more + refusal));
});
