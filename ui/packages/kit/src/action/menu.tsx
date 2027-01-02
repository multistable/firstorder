// SPDX-License-Identifier: Apache-2.0
// A small menu of acts, open over the page under the press that opens it (DS-OVER-004), and walked by
// keyboard. The signed boards draw each act as a link, so it is one here, which acts and goes nowhere.
import type {
  CSSProperties,
  FocusEventHandler,
  KeyboardEvent,
  KeyboardEventHandler,
  MouseEvent,
  MouseEventHandler,
  ReactElement,
  ReactNode,
} from "react";

import { styled } from "../text/index.ts";
import { Off } from "./button.tsx";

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

/** Puts the focus back on the press that opened the menu, from what holds the two or anything in it. */
function goBack(from: Element): void {
  from.closest(".floats")?.querySelector("button")?.focus();
}

/** What shuts a menu, while it is open. */
type Shuts = (() => void) | undefined;

/** Returns what leaves an open menu by Esc, from an act of it or from its press, which takes the focus. */
function leaves(onShut: Shuts): KeyboardEventHandler<HTMLElement> {
  return (event) => {
    if (event.key === "Escape" && onShut !== undefined) {
      event.preventDefault();
      goBack(event.currentTarget);
      onShut();
    }
  };
}

/**
 * Returns what shuts an open menu once the focus is on neither the menu nor its press. Where the window
 * itself lost the focus, what had it is the document's active element still, and the menu stays open.
 */
function left(onShut: Shuts): FocusEventHandler<HTMLElement> {
  return ({ currentTarget: floats, relatedTarget, target }) => {
    if (!floats.contains(relatedTarget) && target.ownerDocument.activeElement !== target) {
      onShut?.();
    }
  };
}

/**
 * What holds a press and the menu that it opens: the press first, then its `Menu` where that is open.
 * `onShut` shuts the menu, and is given while it is open: by Esc, and as the focus leaves the two.
 */
export function Floats({
  onShut,
  children,
}: {
  readonly onShut: Shuts;
  readonly children: ReactNode;
}): ReactElement {
  return (
    // oxlint-disable-next-line jsx-a11y/no-static-element-interactions -- it takes no act: it only minds where the focus stands, and the press and the menu that it holds take theirs
    <span className="floats" onMouseDown={keeps} onKeyDown={leaves(onShut)} onBlur={left(onShut)}>
      {children}
    </span>
  );
}

/** Puts the focus on a menu's first act, as the menu opens. */
function enter(menu: HTMLElement | null): void {
  menu?.querySelector<HTMLElement>("[role=menuitem]")?.focus();
}

/** Walks a menu by the arrow keys, and takes an act by the space bar, as Enter takes a link. */
function walk(event: KeyboardEvent<HTMLElement>): void {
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
    default:
      return;
  }
  event.preventDefault();
}

/** How wide a menu is that holds the reasons of acts that are off: as each in one line, and a column at the least. */
const WIDE: CSSProperties = { width: "max-content", minWidth: "var(--column-width)" };

/** An open menu, named for a screen reader by the press that opens it. It holds each `MenuAct`. At a desk it is `wide` where one of them is off. */
export function Menu({
  label,
  wide = false,
  children,
}: {
  readonly label: string;
  readonly wide?: boolean;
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
        style={wide ? WIDE : undefined}
        onKeyDown={walk}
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

/** Goes nowhere, and leaves the menu open: what the reader pressed is off, and says why where it stands, or cannot be sent. */
function stays(event: MouseEvent): void {
  event.preventDefault();
}

/** The room that an act which cannot be taken has round its word and what stands under that, for the ring of the focus. */
const ROOM: CSSProperties = { paddingBlock: "var(--space-8)" };

/** Returns the word of a menu's act as it is drawn: over its reason where it is off, and hatched where it cannot be sent. */
function worded(word: ReactElement, off: string | undefined, out: boolean): ReactElement {
  if (off !== undefined) {
    return <Off why={off}>{word}</Off>;
  }
  return out ? <span className="k-out">{word}</span> : word;
}

/**
 * An act of a menu, by its place there from 0. One that its reader may not take is `off` for the reason given,
 * which stands beneath it (DS-KIT-002). One that cannot be sent, since the server is `out` of reach, is hatched as a
 * button is then (DS-COND-001). The arrow keys go to either still, so that whoever hears the menu hears it.
 */
export function MenuAct({
  at,
  off,
  out = false,
  onPress,
  children,
}: {
  readonly at: number;
  readonly off?: string | undefined;
  readonly out?: boolean;
  readonly onPress: () => void;
  readonly children: ReactNode;
}): ReactElement {
  const isHeld = out || off !== undefined;
  return (
    <a
      className="k-chooser-option"
      href={`#menu-${String(at)}`}
      role="menuitem"
      aria-disabled={isHeld ? true : undefined}
      style={isHeld ? ROOM : undefined}
      onClick={isHeld ? stays : taken(onPress)}
    >
      <span />
      {worded(<span className={styled("s")}>{children}</span>, off, out)}
    </a>
  );
}
