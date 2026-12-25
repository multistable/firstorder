// SPDX-License-Identifier: Apache-2.0
// A planted fault.
// The fault: a package that the kit's manifest does not name, taken by a path through the tools' installed packages.
import type { TestOptions } from "../../../../../tools/node_modules/vitest/dist/index.d.ts";

/** How a test is run. */
export type Run = TestOptions;
