// SPDX-License-Identifier: Apache-2.0
// The area `frame` of the kit, held to the signed boards by its markup.
import type { ReactElement } from "react";
import { expect, test } from "vitest";

import { Bar, type Place, Where } from "../src/frame/index.ts";
import type { Width } from "../src/text/index.ts";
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
function bar(at: Place, width: Width, initials = "TR"): ReactElement {
  return (
    <Bar
      organisation="Quillmoor"
      initials={initials}
      width={width}
      at={at}
      addresses={ADDRESSES}
      onSearch={press}
    />
  );
}

/**
 * Every bar of the signed boards is the kit's, at a desk and on a phone.
 *
 * Scenario: the bar is drawn at both widths for each of the three people who read the boards, on a page
 * that stands in Projects.
 *
 * Expected behavior:
 * - the kit's six bars and the boards', as a page draws them, are the same.
 */
test("the bar is drawn as the signed boards draw it", () => {
  const drawn = parts(
    ["TR", "PL", "JH"].flatMap((initials) =>
      (["desk", "phone"] as const).map((width) => bar("projects", width, initials)),
    ),
  );

  expect(drawn).toHaveLength(6);
  expect(drawn).toEqual(boards("line"));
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
