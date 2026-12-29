// SPDX-License-Identifier: Apache-2.0
// The list of states that the check `screens` holds, set beside the files that name them. How the
// built page lists them only a browser shows.
import { expect, test } from "vitest";

import { unlisted } from "../../src/screens/states.ts";
import { holding, rooted } from "../helpers/repository.ts";

/**
 * A page whose file of states gives the check no state is told, and is never passed over.
 *
 * Scenario: three pages stand on the disk, each with a file of states, the last one's with an ending
 * that the app does not build, beside a page that has none; and the built page lists two states of the
 * first, then no state at all.
 *
 * Expected behavior:
 * - the files of the second and of the third are told, and neither the first's nor the page without one;
 * - with no state listed, the first's is told too.
 */
test("a file of states that gives no state is told", () => {
  const root = rooted(
    holding({
      "ui/app/src/pages/person/page.ts": "",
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
