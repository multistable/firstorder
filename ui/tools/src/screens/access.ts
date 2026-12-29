// SPDX-License-Identifier: Apache-2.0
// What the accessibility checker says of a drawn page: axe-core's rules for WCAG 2.2, levels A and
// AA, run in the page itself. They hold the name of each control, and the contrast of each text.
import axe from "axe-core";

import type { Page } from "../browser.ts";
import type { Found } from "./compare.ts";

/** The rules that are run, by the tags that axe-core gives them. */
const RULES = {
  runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"] },
  resultTypes: ["violations"],
} satisfies axe.RunOptions;

/** The rules that ask a name of a control: a field's label, a button's, a link's, a part's of ARIA. */
const NAMES = /^label$|-name$/u;

/** Returns a finding for each element that breaks a rule. */
export async function accessFaults(page: Page): Promise<Found[]> {
  await page.evaluate(axe.source);
  const broken = await page.evaluate(async (rules) => {
    // here `axe` is the page's own, which the line above put there
    const { violations } = await axe.run(rules);
    return violations.flatMap(({ id, help, nodes }) =>
      nodes.map(({ html }) => ({ id, help, html })),
    );
  }, RULES);
  return broken.map(({ id, help, html }) => ({
    title: NAMES.test(id) ? "screen-name" : "screen-access",
    says: `${help} (axe-core's \`${id}\`): ${html}`,
  }));
}
