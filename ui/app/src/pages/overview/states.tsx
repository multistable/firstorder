// SPDX-License-Identifier: Apache-2.0
// Overview in each state that a signed board draws, for the check `screens`.
import type { State } from "../../states/state.ts";
import { calm, firstDay, offline, paused, reading, today, unfolded } from "./invented.ts";
import { OverviewPage } from "./overview.tsx";

/** Every state of the page, each with its board. */
export const states: readonly State[] = [
  {
    name: "overview/today",
    board: "overview-10-today",
    draw: () => <OverviewPage port={today} />,
  },
  { name: "overview/calm", board: "overview-12-calm", draw: () => <OverviewPage port={calm} /> },
  {
    name: "overview/first-day",
    board: "overview-14-day-one",
    draw: () => <OverviewPage port={firstDay} />,
  },
  {
    name: "overview/unfolded",
    board: "overview-18-today-open",
    draw: () => <OverviewPage port={today} holds={unfolded} />,
  },
  {
    name: "overview/paused",
    board: "overview-22-paused",
    draw: () => <OverviewPage port={paused} />,
  },
  {
    name: "overview/offline",
    board: "overview-24-offline",
    draw: () => <OverviewPage port={offline} />,
  },
  {
    name: "overview/reading",
    board: "overview-26-reading",
    draw: () => <OverviewPage port={reading} />,
  },
];
