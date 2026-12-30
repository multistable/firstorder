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
