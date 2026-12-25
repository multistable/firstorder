// SPDX-License-Identifier: Apache-2.0
// A planted fault.
// The fault: the file is the tools', taken through the folder where pnpm links the workspace's packages (with `no-restricted-imports` beside).
import type { finding } from "../../../../../node_modules/.pnpm/node_modules/firstorder-ui-tools/src/findings.ts";

/** How a finding is written. */
export type Written = typeof finding;
