// SPDX-License-Identifier: Apache-2.0
// The area `frame` of the kit, held to the signed boards by its markup.
import type { ReactElement, ReactNode } from "react";
import { expect, test } from "vitest";

import { Button } from "../src/action/index.ts";
import { Bar, BarLine, BarWords, Ground, type Place, Where } from "../src/frame/index.ts";
import { Fact, Facts, type Width } from "../src/text/index.ts";
import { boards, onPage, parts, press, wired } from "./helpers/page.ts";
import { drawn as written, signed } from "./helpers/signed.ts";

/** What holds each piece of the boards: a project alone, or a project and a plan of it. */
const IN_INSIGHTS = [{ name: "Insights", href: "#page-project/insights" }];
const IN_STOREFRONT = [{ name: "Storefront", href: "#page-project/storefront" }];
const IN_A_PLAN = [
  { name: "Platform", href: "#page-project/platform" },
  { name: "Move to Postgres 17", href: "#page-plan/PLT-7" },
];

/** Where the boards' links of the bar lead. */
const ADDRESSES = {
  overview: "#page-overview",
  projects: "#page-projects",
  settings: "#page-settings",
};

/** Returns the bar of the boards' organisation, on a page that stands in the place given. */
function bar(at: Place, width: Width, initials = "TR", line?: ReactNode): ReactElement {
  return (
    <Bar
      organisation="Quillmoor"
      initials={initials}
      width={width}
      at={at}
      addresses={ADDRESSES}
      onSearch={press}
    >
      {line}
    </Bar>
  );
}

/** The line that says that the organisation is paused. */
const PAUSED = (
  <BarLine>
    <BarWords>Paused since 15:06 by Mira Okafor</BarWords>
  </BarLine>
);

/** Returns the line that says that the server is out of reach, with the press that asks it again. */
function offline(width: Width): ReactElement {
  return (
    <BarLine>
      <BarWords>
        <Facts>
          <Fact>Offline</Fact>
          <Fact>showing 14:20</Fact>
        </Facts>
      </BarWords>
      <Button look="quiet" size={width === "desk" ? "small" : "regular"} onPress={press}>
        Try again
      </Button>
    </BarLine>
  );
}

/** Returns each bar of the boards at a width: on a page of a piece, on Overview, and there with each of its quiet lines. */
function bars(width: Width): readonly ReactElement[] {
  return [
    bar("projects", width),
    bar("projects", width, "PL"),
    bar("projects", width, "JH"),
    bar("overview", width),
    bar("overview", width, "MO"),
    bar("overview", width, "DQ", PAUSED),
    bar("overview", width, "TR", offline(width)),
  ];
}

/**
 * Every bar of the signed boards is the kit's, at a desk and on a phone.
 *
 * Scenario: the bar is drawn at both widths for each of the three people who read a piece's boards, on a
 * page that stands in Projects, and for two of those who read Overview's, on that page. Then it is drawn
 * there with each of its two quiet lines: the organisation is paused, and the server is out of reach.
 *
 * Expected behavior:
 * - the kit's fourteen bars and the boards', as a page draws them, are the same.
 */
test("the bar is drawn as the signed boards draw it", () => {
  const drawn = parts([...bars("desk"), ...bars("phone")]);

  expect(drawn).toHaveLength(14);
  expect(drawn).toEqual(boards("line"));
});

/** Returns the ground of each signed board, with nothing on it. */
function bare(): string[] {
  return signed("k-board").map(({ markup }) => `${/^<[^>]*>/u.exec(markup)?.[0] ?? ""}</div>`);
}

/** How a ground is drawn: its theme, and whether something on it waits for its reader. No board that is lit was signed in dark. */
const GROUNDS = [
  { theme: "light", lit: false },
  { theme: "light", lit: true },
  { theme: "dark", lit: false },
] as const;

/**
 * The ground of a page is the signed boards', at each width, in each theme, and lit where it waits.
 *
 * Scenario: the ground is drawn at a desk and on a phone, in light and in dark, with nothing on it, and in
 * light also as a page that waits for its reader has it. Of each board the ground is read, and what stands
 * on it is left out.
 *
 * Expected behavior:
 * - the kit's six grounds and the boards' are the same.
 */
test("the ground of a page is drawn as the signed boards draw it", () => {
  const drawn = parts(
    (["desk", "phone"] as const).flatMap((width) =>
      GROUNDS.map(({ theme, lit }) => (
        <Ground key={`${width} ${theme} ${String(lit)}`} width={width} theme={theme} lit={lit}>
          {null}
        </Ground>
      )),
    ),
  );

  expect(drawn).toHaveLength(6);
  expect(drawn).toEqual(onPage(bare()));
});

/**
 * The bar says which place the page stands in, and Search tells of its press.
 *
 * Scenario: the bar is drawn at a desk in each of its two places, and at both widths with a function for
 * Search.
 *
 * Expected behavior:
 * - in each place, that place alone is the current page;
 * - at each width, Search is the one press of the bar, and is given the function.
 */
test("the bar says where the page stands, and tells of Search", () => {
  const current = (at: Place): string[] =>
    [...written(bar(at, "desk")).matchAll(/aria-current="page">(\w+)/gu)].map(
      ([, place = ""]) => place,
    );

  expect([current("overview"), current("projects")]).toEqual([["Overview"], ["Projects"]]);
  expect([
    wired(bar("projects", "desk"), "onClick"),
    wired(bar("projects", "phone"), "onClick"),
  ]).toEqual([[press], [press]]);
});

/** Where the bar leads of an app that has one page built. */
const OVERVIEW_ALONE = { overview: "#page-overview" };

/**
 * The bar draws nothing that leads nowhere, and nobody while it is not known who reads.
 *
 * Scenario: the bar of a page on Overview is drawn with an address for Overview alone and nothing for Search,
 * and before its organisation and its reader are known.
 *
 * Expected behavior:
 * - its one link is that of Overview, which is the current page, and it has no press;
 * - no person is drawn, and the line of the organisation's name holds a space, by which it keeps its height.
 */
test("the bar leaves out what leads nowhere, and its reader until they are known", () => {
  const drawn = written(
    <Bar
      organisation={undefined}
      initials={undefined}
      width="desk"
      at="overview"
      addresses={OVERVIEW_ALONE}
      onSearch={undefined}
    />,
  );

  expect([...drawn.matchAll(/<(?:a|button) [^>]*>[^<]*/gu)].map(([tag]) => tag)).toEqual([
    '<a class="k-tab" href="#page-overview" aria-current="page">Overview',
  ]);
  expect(drawn).not.toContain("k-who");
  expect(drawn).toContain('<span class="k-mono-title">&nbsp;</span>');
});

/**
 * Where a piece stands is drawn as the signed boards draw it, inside a plan or outside any.
 *
 * Scenario: the line is drawn for the six pieces of the boards: three in a project alone, and three in
 * a plan of it.
 *
 * Expected behavior:
 * - the kit's six and the boards', each in the element that names it for a screen reader, are the same.
 */
test("where a piece stands is drawn as the signed boards draw it", () => {
  const lines = signed("now").filter(({ within }) => within === "nav");

  const drawn = parts([
    <Where key="INS-12" within={IN_INSIGHTS} piece="INS-12" />,
    <Where key="STO-19" within={IN_STOREFRONT} piece="STO-19" />,
    <Where key="STO-21" within={IN_STOREFRONT} piece="STO-21" />,
    ...["PLT-28", "PLT-30", "PLT-32"].map((piece) => (
      <Where key={piece} within={IN_A_PLAN} piece={piece} />
    )),
  ]);

  expect(drawn).toHaveLength(6);
  expect(drawn).toEqual(
    onPage(lines.map(({ markup }) => `<nav aria-label="Where it stands">${markup}</nav>`)),
  );
});

/** What holds the same piece, where its plan alone has an address. */
const PLAN_LINKED = IN_A_PLAN.map(({ name, href }, at) => (at === 0 ? { name } : { name, href }));

/**
 * What holds a piece and has no page to lead to stands by its name.
 *
 * Scenario: where a piece of a plan stands is drawn with the plan's address alone.
 *
 * Expected behavior:
 * - the line is as it is with both addresses, but that the project's name is no link.
 */
test("what holds a piece and has no address is drawn by its name, with no link", () => {
  const [project, plan] = IN_A_PLAN.map(({ name, href }) => ({
    name,
    link: `<a class="k-link" href="${href}">${name}</a>`,
  }));

  const linked = written(<Where within={IN_A_PLAN} piece="PLT-28" />);
  const drawn = written(<Where within={PLAN_LINKED} piece="PLT-28" />);

  expect(linked).toContain(plan?.link);
  expect(drawn).toBe(linked.replace(String(project?.link), String(project?.name)));
  expect(drawn).toContain(plan?.link);
  expect([...drawn.matchAll(/<a /gu)]).toHaveLength(1);
});
