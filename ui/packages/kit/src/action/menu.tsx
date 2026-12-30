// SPDX-License-Identifier: Apache-2.0
// A small menu of acts, open over the page under the press that opens it (DS-OVER-004), and walked by
// keyboard. The signed boards draw each act as a link, so it is one here, which acts and goes nowhere.
import type {
  FocusEventHandler,
  KeyboardEventHandler,
  MouseEvent,
  MouseEventHandler,
  ReactElement,
  ReactNode,
} from "react";

import { styled } from "../text/index.ts";

/**
 * Keeps the focus in the menu, or gives it to the press, as a pointer goes down on either. Safari gives
 * neither a link nor a button the focus then, so a menu that shuts as the focus leaves it would be gone
 * before the pointer comes up on its act.
 */
function keeps(event: MouseEvent<HTMLElement>): void {
  event.preventDefault();
  if (event.target instanceof Element) {
    event.target.closest("button")?.focus();
  }
}

/** What holds a press and the menu that it opens: the press first, then its `Menu` where that is open. */
export function Floats({ children }: { readonly children: ReactNode }): ReactElement {
  return (
    // oxlint-disable-next-line jsx-a11y/no-static-element-interactions -- it takes no act: it only says where the focus stands, and the press and the menu that it holds take theirs
    <span className="floats" onMouseDown={keeps}>
      {children}
    </span>
  );
}

/** Puts the focus on a menu's first act, as the menu opens. */
function enter(menu: HTMLElement | null): void {
  menu?.querySelector<HTMLElement>("[role=menuitem]")?.focus();
}

/** Puts the focus back on the press that opened the menu, from anything in it. */
function goBack(from: Element): void {
  from.closest(".floats")?.querySelector("button")?.focus();
}

/** Returns what walks a menu by the arrow keys, takes an act by the space bar too, and leaves by Esc, back to the press that opened it. */
function walks(onShut: () => void): KeyboardEventHandler<HTMLElement> {
  return (event) => {
    const { currentTarget: menu, key, target } = event;
    const acts = [...menu.querySelectorAll<HTMLElement>("[role=menuitem]")];
    const at = acts.findIndex((act) => act === target);
    switch (key) {
      case "ArrowDown":
        acts[(at + 1) % acts.length]?.focus();
        break;
      case "ArrowUp":
        acts.at(at - 1)?.focus();
        break;
      case " ":
        acts[at]?.click();
        break;
      case "Escape":
        goBack(menu);
        onShut();
        break;
      default:
        return;
    }
    event.preventDefault();
  };
}

/** Returns what shuts a menu once the focus leaves it for anything but the press that opened it, which shuts it itself. */
function left(onShut: () => void): FocusEventHandler<HTMLElement> {
  return ({ currentTarget: menu, relatedTarget }) => {
    if (menu.closest(".floats")?.contains(relatedTarget) !== true) {
      onShut();
    }
  };
}

/** An open menu, named for a screen reader by the press that opens it. It holds each `MenuAct`. */
export function Menu({
  label,
  onShut,
  children,
}: {
  readonly label: string;
  readonly onShut: () => void;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <div className="float float-end">
      {/* oxlint-disable-next-line jsx-a11y/interactive-supports-focus -- the focus stands on one of its acts, never on the menu itself */}
      <div
        ref={enter}
        className="k-chooser"
        role="menu"
        aria-label={label}
        onKeyDown={walks(onShut)}
        onBlur={left(onShut)}
      >
        {children}
      </div>
    </div>
  );
}

/** Returns what takes an act of a menu, and goes nowhere: the focus goes back before the menu shuts, or it would be lost with it. */
function taken(onPress: () => void): MouseEventHandler {
  return (event) => {
    event.preventDefault();
    goBack(event.currentTarget);
    onPress();
  };
}

/** An act of a menu, by its place there from 0. */
export function MenuAct({
  at,
  onPress,
  children,
}: {
  readonly at: number;
  readonly onPress: () => void;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <a
      className="k-chooser-option"
      href={`#menu-${String(at)}`}
      role="menuitem"
      onClick={taken(onPress)}
    >
      <span />
      <span className={styled("s")}>{children}</span>
    </a>
  );
}
