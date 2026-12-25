// SPDX-License-Identifier: Apache-2.0
// A planted fault.
import { SHAPES } from "../../state/look.ts";

/** The first shape. */
// The fault: the export does not state its type, which only another file could tell.
export const first = SHAPES.slice(0, 1);
