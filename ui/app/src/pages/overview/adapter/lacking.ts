// SPDX-License-Identifier: Apache-2.0
// What Overview draws or does and the server answers in no way that the TypeScript client has. While this
// holds anything the page is not built for a reader and no link leads to it: the app has no value of this
// type to give the adapter. A field goes with the change that answers it.
//
// How many pieces of a project stand where, and how long an ask has waited, are not among them: the first
// is read, and the second is counted from what an ask says.
import type { FramePort, InForce } from "../../../shell/port.ts";
import type { Acts, Project, Today } from "../port.ts";

/** What the adapter cannot read, nor ask for. */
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
  /** What the reader does about those asks by a command that the server has: each is about the ask's card, which is read with the asks. */
  readonly answers: Pick<Acts, "signOff" | "accept" | "takeOver" | "answer">;
  /** No command raises a budget. */
  readonly raise: Acts["raise"];
  /** No command passes on an agent's words that are held. */
  readonly passOn: Acts["passOn"];
  /** Which projects the reader has, with the name of each and the address of its page: a card names its board by an id, and the page is not built. The first day names the first of them. */
  readonly projects: readonly Pick<Project, "project" | "name" | "href">[];
  /** Whether a repository is connected: once one is, a day with nothing open is not the first. */
  readonly connected: boolean;
  /** Whether any piece that the reader may read was ever at work, after which no day is the first: the list holds the open pieces alone. It is true for none that they may not read, so that the page never tells by it that a board closed to them exists. */
  readonly everAtWork: boolean;
  /** Where the reader connects one, or nothing where they may not: no endpoint says whether they may, and the page of the settings is not built. */
  readonly connect: string | undefined;
  /** Whether the organisation is paused, since when and by whom. No command pauses one yet. */
  readonly paused: Extract<InForce, { readonly kind: "paused" }> | undefined;
}
