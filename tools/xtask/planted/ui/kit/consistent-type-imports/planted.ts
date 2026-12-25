// SPDX-License-Identifier: Apache-2.0
// A planted fault.
// The fault, two lines down: a type of a package that the kit's manifest does not name, written as `import("…")` by a path through the tools' installed packages.
/** How a test is run. */
export type Run = import("../../../../../tools/node_modules/vitest/dist/index.d.ts").TestOptions;
