// SPDX-License-Identifier: Apache-2.0
// The list of states that the check `screens` holds, set beside the files that name them. How the
// built page lists them only a browser shows.
import { expect, test } from "vitest";

import { unlisted } from "../../src/screens/states.ts";
import { holding, rooted } from "../helpers/repository.ts";

/** The file of a page that is not built yet, as the app writes one. */
const UNBUILT = [
  'import { type Page, UNBUILT } from "../../shell/page.ts";',
  "",
  "/** The page, which is not built yet. */",
  "export const page: Page = UNBUILT;",
  "",
].join("\n");
/** The file of a page that is built. */
const BUILT = UNBUILT.replace("= UNBUILT;", '= { kind: "built", draw: () => null };');

/**
 * A page whose file of states gives the check no state is told, and is never passed over.
 *
 * Scenario: three pages stand on the disk, each with a file of states, the last one's with an ending
 * that the app does not build, beside a page that is not built yet and has none; and the built page
 * lists two states of the first, then no state at all.
 *
 * Expected behavior:
 * - the files of the second and of the third are told, and neither the first's nor the page without one;
 * - with no state listed, the first's is told too.
 */
test("a file of states that gives no state is told", () => {
  const root = rooted(
    holding({
      "ui/app/src/pages/person/page.ts": UNBUILT,
      "ui/app/src/pages/piece/states.tsx": "",
      "ui/app/src/pages/plan/states.tsx": "",
      "ui/app/src/pages/project/states.ts": "",
    }),
  );
  const listed = ["piece/question", "piece/brief"].map((name) => ({ name, board: "" }));
  const others = ["ui/app/src/pages/plan/states.tsx", "ui/app/src/pages/project/states.ts"];

  expect(unlisted(root, listed)).toEqual(others);
  expect(unlisted(root, [])).toEqual(["ui/app/src/pages/piece/states.tsx", ...others]);
});

/**
 * A page that is built and gives the check no state is told by its own file, and one that is not
 * built yet is passed over.
 *
 * Scenario: eight pages stand on the disk. Overview is not built yet. Of those that are built, the
 * piece has a file of states and a plan has none; the piece's trace, in a folder within the piece's,
 * has a file of states that the app's list does not take; a project's file, with an ending of its own,
 * names `UNBUILT` in a comment alone; the projects' file is empty; the settings' gives a page that is
 * not built beside one that is; and the sign-in has a file of states with an ending that the app does
 * not build. The built page lists a state of the piece, then no state at all.
 *
 * Expected behavior:
 * - the page that is not built yet is never told, nor the piece while its state is listed;
 * - each built page without a file of states that the list takes is told by its page's file, the
 *   trace among them;
 * - the sign-in, and the piece with no state listed, are told once, by the file of states.
 */
test("a built page that gives no state is told", () => {
  const pages = "ui/app/src/pages";
  const root = rooted(
    holding({
      [`${pages}/overview/page.ts`]: UNBUILT,
      [`${pages}/piece/page.ts`]: BUILT,
      [`${pages}/piece/states.tsx`]: "",
      [`${pages}/piece/trace/page.ts`]: BUILT,
      [`${pages}/piece/trace/states.tsx`]: "",
      [`${pages}/plan/page.ts`]: BUILT,
      [`${pages}/project/page.tsx`]: `// export const page: Page = UNBUILT;\n${BUILT}`,
      [`${pages}/projects/page.ts`]: "",
      [`${pages}/settings/page.ts`]: `${UNBUILT}export const other = { kind: "built" };\n`,
      [`${pages}/sign-in/page.ts`]: BUILT,
      [`${pages}/sign-in/states.ts`]: "",
    }),
  );
  const told = [
    `${pages}/piece/trace/page.ts`,
    `${pages}/plan/page.ts`,
    `${pages}/project/page.tsx`,
    `${pages}/projects/page.ts`,
    `${pages}/settings/page.ts`,
    `${pages}/sign-in/states.ts`,
  ];

  expect(unlisted(root, [{ name: "piece/question", board: "" }])).toEqual(told);
  expect(unlisted(root, [])).toEqual([`${pages}/piece/states.tsx`, ...told]);
});
