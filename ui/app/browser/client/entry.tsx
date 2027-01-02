// SPDX-License-Identifier: Apache-2.0
// The page of a piece as its adapter reads it, with every act of its own, put in the document of the built app by
// the test beside this folder: the app's page of a piece is given no act yet. Restart, which the adapter leaves
// out, is added too, so that the page's menu holds two acts.
import { createRoot } from "react-dom/client";

import { actsOf } from "../../src/pages/piece/adapter/acts.ts";
import { type Acting, pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import { PiecePage } from "../../src/pages/piece/piece.tsx";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { askIn } from "../../src/shell/addresses.ts";
import type { Kept } from "../../src/shell/server/again.ts";
import { sender } from "../../src/shell/server/calls.ts";

/** When the page is read. */
const now = "2026-12-10T14:20:00Z";

// no token is given: a person is signed in to the app by a cookie, which no script reads
const credentials = { url: location.origin };
const send = sender();

/** Returns every act on the piece, with Restart, which the page offers and does not call: here it is its Pause. */
const acting: Acting = (read, ask) => {
  const acts = actsOf(credentials, { org: "quillmoor", now, zone: "UTC", ask }, read, send);
  return { ...acts, restart: acts.pause };
};

/** Returns the page's port by what was read, whose reader may take Restart where they may pause, since no permission of it is published. */
function restarts(facts: Omit<PiecePort, keyof Kept>): PiecePort {
  const { role, holds } = facts.may;
  return { ...facts, now, may: { role, holds: { ...holds, restart: holds.pause } } };
}

/** Is told that nobody is signed in, which no test here has happen. */
function leave(): void {
  // the page stays
}

const at = { piece: "PLT-28", ask: askIn(location.hash) };
const { calls } = pieceOf(credentials, at, leave, acting);
await calls.who();
const given = await calls.whole();
if (given.kind === "read" && given.facts.piece !== undefined) {
  const root = document.createElement("div");
  document.body.append(root);
  createRoot(root).render(<PiecePage port={restarts(given.facts)} />);
}
