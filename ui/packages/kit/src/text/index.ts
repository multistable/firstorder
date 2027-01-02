// SPDX-License-Identifier: Apache-2.0
// The area `text` of the kit: what a page says in words, each kind in its type style, the width that a
// page is laid out for, and how the focus goes to words that a press opens or brings in.
export { Caption, SectionHead } from "./caption.tsx";
export { ComparedCode } from "./code.tsx";
export { Fact, Facts } from "./facts.tsx";
export {
  bringing,
  brought,
  focused,
  following,
  type Follows,
  givenFocus,
  takenUp,
} from "./focus.ts";
export { Instant } from "./instant.tsx";
export { PieceKey } from "./key.tsx";
export { Paragraph } from "./paragraph.tsx";
export { type Style, styled } from "./style.ts";
export { LoneTitle, Title } from "./title.tsx";
export type { Width } from "./width.ts";
