// SPDX-License-Identifier: Apache-2.0
// The page of Overview: what waits on the reader, over every project. It is drawn in every state that was
// signed for it here, by `overview.tsx` from its port, and is not built for a reader while the server lacks
// a fact of it: `adapter/lacking.ts` says which.
import { type Page, UNBUILT } from "../../shell/page.ts";

/** The page, which is not built yet. */
export const overview: Page = UNBUILT;
