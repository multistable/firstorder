// SPDX-License-Identifier: Apache-2.0
// Words of Overview for its port's facts, each as the signed boards write it: what an ask wants, and how
// many pieces stand where. The page's other words stand in the parts that draw them.
import type { Count } from "firstorder-kit/table";

import { joined } from "../../shell/when.ts";
import type { Project, Wants } from "./port.ts";

/** Returns what an ask wants of the reader. */
export function wanted({ kind }: Wants): string {
  switch (kind) {
    case "sign-off":
      return "your sign-off";
    case "acceptance":
      return "your acceptance";
    case "budget":
      return "your word on its budget";
    case "question":
    case "held":
      return "your answer";
  }
}

/** The heads of the columns that a project's pieces are counted in. */
export const HEADS = ["Waiting", "Working", "Needs a person", "Landing"] as const;

/** Returns a count with its words, and whether it is said in amber. */
function said(count: number, words: string, yours = false): Count {
  return { count, words: joined(String(count), words), yours };
}

/** Returns a project's count for each of those columns. `yours` says that the project has an ask for the reader, by which the count of those that need a person is in amber, whichever piece the ask is about. */
export function counted(
  { waiting, working, person, landing }: Project,
  yours: boolean,
): readonly Count[] {
  return [
    said(waiting, "waiting"),
    said(working, "working"),
    said(person, person === 1 ? "needs a person" : "need a person", yours),
    said(landing, "landing"),
  ];
}
