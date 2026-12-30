// SPDX-License-Identifier: Apache-2.0
// A planted fault.
// The fault: the TypeScript client publishes it, and the package does not depend on the client.
import type { WorkOrder } from "firstorder/contracts/work-order";

/** What is shown. */
export type Shown = WorkOrder;
