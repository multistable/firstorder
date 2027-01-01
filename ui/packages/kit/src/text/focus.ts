// SPDX-License-Identifier: Apache-2.0
// Where the focus goes as a press opens something, or brings it in: to that thing, so that the keyboard
// goes on from there and a screen reader says it.

/**
 * Puts the focus on something that takes none by itself, as a paragraph. The tab key passes over it still.
 * A script says so, since the boards' markup says nothing of it.
 */
export function focused(element: HTMLElement, how?: FocusOptions): void {
  element.tabIndex = -1;
  element.focus(how);
}

/**
 * Puts the focus on what a press brought in. That stands where the press stood, so the page is not moved
 * to it: a page that is laid out anew, as its window turns, draws it again and stays where it is.
 */
export function brought(element: HTMLElement | null): void {
  if (element !== null) {
    focused(element, { preventScroll: true });
  }
}

/**
 * Puts the focus on something where nothing has it. What had the focus is gone from the page then, and a
 * browser says that nothing has it, or that the page as a whole does. Where something else took it meanwhile
 * it stays there. The page is not moved.
 */
export function takenUp(element: HTMLElement | null): void {
  if (element !== null) {
    const { activeElement, body } = element.ownerDocument;
    if (activeElement === null || activeElement === body) {
      focused(element, { preventScroll: true });
    }
  }
}

/** How words may take the focus: as a press brought them in, or as what stood before them is gone by the reader's own act, and the focus with it. */
export interface Arrives {
  readonly broughtIn: boolean;
  readonly follows: boolean;
}

/** Returns what gives words the focus in the way that they arrive, as React's `ref`; and nothing for words that the page draws by itself. */
export function givenFocus({ broughtIn, follows }: Arrives): typeof brought | undefined {
  if (broughtIn) {
    return brought;
  }
  return follows ? takenUp : undefined;
}
