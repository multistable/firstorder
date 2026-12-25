// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at bf926c90, by The kinegraph Authors; unchanged but for this line and the words of its comments.
// How the kit draws a state: the shape of its mark, its tone and its word. These are the kit's own
// looks, as the boards of a canvas draw them; which state a value of the TypeScript client takes
// is a screen's to say.

/**
 * Every shape of a mark. Each differs from every other in form or fill, so that a state reads
 * without colour: plain squares, open, filled or marked; the shapes of what waits; and squares
 * set inside a square, each named as the board that draws it describes it.
 */
export const SHAPES = [
  "hollow",
  "half-lit",
  "solid",
  "cross-cut",
  "one-bar",
  "two-bars",
  "clock-hand",
  "dashed",
  "struck",
  "arrow-out",
  "hourglass",
  "square-in-square",
  "diamond",
  "barred-diamond",
  "double-bar",
  "inset-filled",
  "inset-bar",
  "inset-cross",
] as const;

/** A mark's shape: one of `SHAPES`. */
export type Shape = (typeof SHAPES)[number];

/** Every tone: what a state is drawn in, as the kit's classes `k-tone-` give it. */
export const TONES = ["settled", "running", "failed", "quiet", "person"] as const;

/** A tone: one of `TONES`. */
export type Tone = (typeof TONES)[number];

/** How the kit draws a state: its mark's shape, its tone, and the word that stands beside it. */
export interface Look {
  readonly shape: Shape;
  readonly tone: Tone;
  readonly word: string;
}
