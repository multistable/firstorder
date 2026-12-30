// SPDX-License-Identifier: Apache-2.0
// The page of a piece: its brief, its work and what it waits on. It is drawn in every state that was
// signed, by `piece.tsx` from its port, and is not built for a reader while the port's adapter lacks a
// fact or an act: `adapter/lacking.ts` says which.
import { type Page, UNBUILT } from "../../shell/page.ts";

/** The page, which is not built yet. */
export const piece: Page = UNBUILT;
