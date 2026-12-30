// SPDX-License-Identifier: Apache-2.0
// What the check `screens` plants, held to the kinds of finding that it knows. That each plant is
// refused by its own finding only a browser shows, and each run of the check proves it.
import { expect, test } from "vitest";

import { MENDS } from "../../src/screens/compare.ts";
import { PLANTS, UNPLANTED } from "../../src/screens/planted.ts";

/**
 * Every kind of finding has a plant that it refuses, so that a kind that stops working fails the run,
 * but the kinds that are named as not planted, each with its reason.
 *
 * Scenario: the titles of the plants are read, and the titles of every finding that the check knows.
 *
 * Expected behavior:
 * - the titles planted and the titles named as not planted are, together, every title, and none is in
 *   both.
 */
test("every kind of finding is planted, or named as not planted", () => {
  const planted = new Set(PLANTS.map(({ title }) => title));

  expect([...planted, ...Object.keys(UNPLANTED)].toSorted()).toEqual(Object.keys(MENDS).toSorted());
});
