// SPDX-License-Identifier: Apache-2.0
// The page of a piece as its adapter reads it, put in the document of the built app by the test beside
// this folder: the bundle draws no page yet, since the adapter lacks what is invented here. Restart,
// which the adapter leaves out, is added too, so that the page's menu holds two acts. Its reader may do
// everything, or nothing but read where the address says so.
import { createRoot } from "react-dom/client";

import { pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import { PiecePage } from "../../src/pages/piece/piece.tsx";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { askIn } from "../../src/shell/addresses.ts";
import { sender } from "../../src/shell/calls.ts";
import { lacking } from "../../tests/helpers/card.ts";

/**
 * Returns the port with Restart, which the page offers and does not call: here it is the invented
 * Pause, and its reader may take it where they may pause, since no permission of it is published.
 */
function restarts(port: PiecePort): PiecePort {
  const holds = { ...port.may.holds, restart: port.may.holds.pause };
  return {
    ...port,
    may: { ...port.may, holds },
    acts: { ...port.acts, restart: port.acts.pause },
  };
}

const at = {
  org: "quillmoor",
  piece: "PLT-28",
  ask: askIn(location.hash),
  now: "2026-12-10T14:20:00Z",
};
const may = location.search === "?may=read" ? { holds: [], answers: [] } : {};
// no token is given: a person is signed in to the app by a cookie, which no script reads
const given = await pieceOf({ url: location.origin }, at, sender(), lacking(may));
if (given.kind === "drawn") {
  const root = document.createElement("div");
  document.body.append(root);
  createRoot(root).render(<PiecePage port={restarts(given.port)} />);
}
