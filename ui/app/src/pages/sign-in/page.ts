// SPDX-License-Identifier: Apache-2.0
// The page of the sign-in: where a person who is not signed in is asked to.
import type { Built } from "../../shell/page.ts";
import { signInHere } from "./adapter/mounted.tsx";

/** The page. Its address holds no word that it is drawn from: it reads the query, and what stands after `#`, itself. */
export const signIn: Built = { kind: "built", draw: signInHere };
