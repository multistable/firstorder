// SPDX-License-Identifier: Apache-2.0
// A planted fault.
// The fault, two lines down: a type of a package that the kit's manifest does not name, written as `import("…")` by a path through the tools' installed packages.
/** How a file is laid out. */
export type Layout = import("../../../../../tools/node_modules/prettier/index.d.ts").Options;
