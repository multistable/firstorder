// SPDX-License-Identifier: Apache-2.0
// A planted fault.
// The fault: the TypeScript client publishes it, and the package does not depend on the client.
import type { Board } from "firstorder/contracts/boards";

/** What is shown. */
export type Shown = Board;
