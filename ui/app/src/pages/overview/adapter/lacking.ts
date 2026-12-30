// SPDX-License-Identifier: Apache-2.0
// What Overview draws and the server answers in no way that the TypeScript client has. While this holds
// anything the page is not built for a reader and no link leads to it. The adapter that is to be written
// takes a value of this type from its caller, and the app has none. A field goes with the change that
// answers it. The list is not whole: no endpoint says whether the reader may connect a repository, and
// no command raises a budget or passes held words on. Their fields come with the adapter.
//
// How many pieces of a project stand where, and how long an ask has waited, are not among them: the first
// is read, and the second is counted from what an ask says.
import type { FramePort, InForce } from "../../../shell/port.ts";
import type { Project, Today } from "../port.ts";

/** What the adapter cannot read. */
export interface Lacking {
  /** Who reads the page: no endpoint says who its caller is. */
  readonly reader: string;
  /** The organisation's name and its zone, which an administrator alone may read. */
  readonly organisation: string;
  readonly zone: string;
  /** Finds pieces: no endpoint finds one by its words. */
  readonly search: FramePort["search"];
  /** The asks that wait for the reader: they are read a card at a time, and none says whose it is to answer. */
  readonly asks: Today["asks"];
  /** Which projects the reader has, and the name of each: a card names its board by an id. */
  readonly projects: readonly Pick<Project, "project" | "name">[];
  /** Whether a repository is connected, by which it is the first day or not. */
  readonly connected: boolean;
  /** Whether the organisation is paused, since when and by whom. No command pauses one yet. */
  readonly paused: Extract<InForce, { readonly kind: "paused" }> | undefined;
}
