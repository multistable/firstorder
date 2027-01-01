// SPDX-License-Identifier: Apache-2.0
// The data that the signed boards of Overview draw, as the page's port gives it: a port for each state.
// It is invented, and stands behind the page for the check alone.
import { EVERY_PLACE } from "../../shell/frame.tsx";
import type { Done } from "../../shell/port.ts";
import type { Held } from "./drawn.ts";
import type { Asked, OverviewPort, Project, Stands } from "./port.ts";

/** Does nothing, and says that it was done. */
function done(): Done {
  return Promise.resolve("done");
}

/** Opens nothing: no signed board draws what Ask for changes and Edit open. */
function nothing(): void {
  // the boards draw the presses alone
}

/** Returns the port of Overview as a person reads it at an instant. */
function port(reader: string, now: string, stands: Stands): OverviewPort {
  return {
    organisation: "Quillmoor",
    reader,
    zone: "UTC",
    now,
    leads: EVERY_PLACE,
    search: () => Promise.resolve([]),
    stands,
    acts: {
      signOff: done,
      accept: done,
      raise: done,
      takeOver: done,
      answer: done,
      passOn: done,
      write: nothing,
    },
  };
}

/** Returns a project of the boards, with how many of its pieces wait, are worked, need a person and are landing. */
function project(
  name: string,
  [waiting, working, person, landing]: readonly [number, number, number, number],
): Project {
  const id = name.toLowerCase();
  return { project: id, name, href: `#page-project/${id}`, waiting, working, person, landing };
}

/** The piece that asks for two things. */
const LIMITS = {
  kind: "piece",
  key: "PLT-29",
  title: "Read the pool's limits from the new config",
  href: "#page-piece/PLT-29",
} as const;

/** The six asks that wait for Tomás Reyes. */
const ASKS: readonly Asked[] = [
  {
    ask: "limits-sign-off",
    card: "c-29",
    project: "platform",
    thing: LIMITS,
    wants: { kind: "sign-off" },
    asked: "2026-12-10T12:15:00Z",
    says: "Its checks passed in both repositories and the review found nothing.",
  },
  {
    ask: "postgres-revision-4",
    card: "c-7",
    project: "platform",
    thing: { kind: "plan", title: "Move to Postgres 17", revision: 4, href: "#page-plan/PLT-7" },
    wants: { kind: "acceptance" },
    asked: "2026-12-10T13:40:00Z",
    says: "The suite ran clean on 17, so PLT-33's fallback guards nothing that the tests have not shown.",
  },
  {
    ask: "workers-budget",
    card: "c-46",
    project: "platform",
    thing: {
      kind: "piece",
      key: "PLT-46",
      title: "Raise the queue's worker count",
      href: "#page-piece/PLT-46",
    },
    wants: { kind: "budget", to: 250 },
    asked: "2026-12-10T13:55:00Z",
    says: "It is one check away from landing.",
  },
  {
    ask: "refunds-day",
    card: "c-12",
    project: "insights",
    thing: {
      kind: "piece",
      key: "INS-12",
      title: "Why did Tuesday's refunds total drop?",
      href: "#page-piece/INS-12",
    },
    wants: {
      kind: "question",
      options: [
        { option: "settled", says: "By the day they settled", recommended: true },
        { option: "made", says: "By the day they were made", recommended: false },
      ],
    },
    asked: "2026-12-10T14:05:00Z",
    says: "Count the refunds by the day they settled, or by the day they were made?",
  },
  {
    ask: "currency-reply",
    card: "c-20",
    project: "storefront",
    thing: {
      kind: "piece",
      key: "STO-20",
      title: "The order email shows the wrong currency",
      href: "#page-piece/STO-20",
    },
    wants: { kind: "held" },
    asked: "2026-12-10T14:10:00Z",
    says: "They say the cause and that the fix lands today, and quote no record.",
  },
  {
    ask: "limits-pull-request",
    card: "c-29",
    project: "platform",
    thing: LIMITS,
    wants: {
      kind: "question",
      options: [
        { option: "link", says: "Link it", recommended: false },
        { option: "other", says: "Not this piece", recommended: false },
      ],
    },
    asked: "2026-12-10T14:12:00Z",
    says: "Jun Hale's web #233 names this piece and touches a path that its brief does not expect: is it this piece's?",
  },
];

/** An ordinary day: six asks wait for the reader. */
export const today: OverviewPort = port("Tomás Reyes", "2026-12-10T14:20:00Z", {
  kind: "today",
  asks: ASKS,
  projects: [
    project("Insights", [1, 1, 1, 0]),
    project("Platform", [4, 3, 3, 2]),
    project("Storefront", [2, 2, 3, 2]),
  ],
});

/** What the page holds where its signed board draws all six of them, which nobody's press brought in. */
export const unfolded: Held = { all: true, brought: undefined };

/** Nothing needs the reader. */
export const calm: OverviewPort = port("Tomás Reyes", "2026-12-10T14:20:00Z", {
  kind: "today",
  asks: [],
  projects: [
    project("Insights", [0, 1, 0, 0]),
    project("Platform", [1, 3, 1, 3]),
    project("Storefront", [3, 1, 1, 0]),
  ],
});

/** The first day, before any work. */
export const firstDay: OverviewPort = port("Mira Okafor", "2026-12-10T14:20:00Z", {
  kind: "first-day",
  connect: { project: "Platform", at: "#page-settings" },
});

/** The organisation is paused, and nothing needs the reader. */
export const paused: OverviewPort = {
  ...port("Dara Quinn", "2026-12-10T15:20:00Z", {
    kind: "today",
    asks: [],
    projects: [project("Insights", [2, 0, 1, 0]), project("Storefront", [5, 0, 2, 2])],
  }),
  inForce: { kind: "paused", since: "2026-12-10T15:06:00Z", by: "Mira Okafor" },
};

/** The ordinary day as it was last read, six minutes after the server went out of reach. */
export const offline: OverviewPort = {
  ...today,
  now: "2026-12-10T14:26:00Z",
  inForce: {
    kind: "out-of-reach",
    read: "2026-12-10T14:20:00Z",
    tryAgain: () => {
      // nothing is asked again of data that is invented
    },
  },
};

/** The page is being read for the first time. */
export const reading: OverviewPort = port("Tomás Reyes", "2026-12-10T14:20:00Z", {
  kind: "reading",
});
