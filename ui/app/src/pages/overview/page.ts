// SPDX-License-Identifier: Apache-2.0
// The page of Overview: what waits on the reader, over every project. It is where whoever signs in arrives.
import type { Built } from "../../shell/page.ts";
import { overviewHere } from "./adapter/mounted.tsx";

/** The page. Its address holds no word that it is drawn from. */
export const overview: Built = { kind: "built", draw: overviewHere };
