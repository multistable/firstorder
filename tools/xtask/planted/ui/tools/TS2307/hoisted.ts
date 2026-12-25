// SPDX-License-Identifier: Apache-2.0
// A planted fault.
// The fault: the file is the kit's, taken through the folder where pnpm links the workspace's packages (with `no-restricted-imports` beside).
import type { Tone } from "../../../../node_modules/.pnpm/node_modules/firstorder-kit/src/state/look.ts";

/** A tone that a state is drawn in. */
export type Drawn = Tone;
