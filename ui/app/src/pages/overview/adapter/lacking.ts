// SPDX-License-Identifier: Apache-2.0
// What Overview draws or does and its adapter does not get from the server yet: most of it the server answers
// in no way that the TypeScript client has, and where it does, the field says which call gives it. While this
// holds anything the page is not built for a reader and no link leads to it: the app has no value of this
// type to give the adapter. A field goes with the change by which the adapter asks for it.
//
// What waits for the reader, what they do about it by a command, and how many pieces of a project stand
// where are not among them: each is read or sent by the adapter.
import type { FramePort, InForce } from "../../../shell/port.ts";
import type { Acts, Project } from "../port.ts";

/** What the adapter is given, since it does not get it from the server yet. */
export interface Lacking {
  /** Who reads the page: `GET /v1/caller` says it, and the adapter does not ask it yet. The list of the asks is the caller's own, and names nobody. */
  readonly reader: string;
  /** The organisation's name and its zone, which `GET /v1/caller` says too, to whoever is signed in. */
  readonly organisation: string;
  readonly zone: string;
  /** Finds pieces: no endpoint finds one by its words. */
  readonly search: FramePort["search"];
  /** The address of a piece's page, by the piece's key: that page is not built, so the app has no address to give for it. */
  readonly pieceAt: (key: string) => string;
  /** No command raises a budget, and no ask says that one was spent. */
  readonly raise: Acts["raise"];
  /** No command passes on an agent's words that are held. An ask of the kind `held` says which are, and a day on which one waits is undrawn until one does. */
  readonly passOn: Acts["passOn"];
  /**
   * Which projects the reader has, with the name of each and the address of its page: no endpoint lists the
   * boards, a board has an id and no name, and the page is not built. The first day names the first of them.
   *
   * None is to be on a board that the policy hides, and no endpoint says which boards it hides. The server
   * counts such a board where it is named, and leaves it out of the count over every board. So a day on which
   * a card of it is open is undrawn, but for one on which as many are open in the same roles on boards that
   * are none of these: that day is drawn, and says nothing of those. One answer that gives each board with
   * its counts would end this.
   */
  readonly projects: readonly Pick<Project, "project" | "name" | "href">[];
  /** Whether a repository is connected, which the policy alone says, and an administrator alone may read: once one is, a day with nothing open is not the first. */
  readonly connected: boolean;
  /** Whether any piece that the reader may read was ever at work, after which no day is the first: the list and its counts hold the open pieces alone. It is true for none that they may not read, so that the page never tells by it that a board closed to them exists. */
  readonly everAtWork: boolean;
  /** Where the reader connects one, or nothing where they may not: no endpoint says whether they may, and the page of the settings is not built. */
  readonly connect: string | undefined;
  /** Whether the organisation is paused, since when and by whom. No command pauses one yet, and no endpoint says that one is. */
  readonly paused: Extract<InForce, { readonly kind: "paused" }> | undefined;
}
