// SPDX-License-Identifier: Apache-2.0
// A hook that React itself runs, with no browser: in a component that draws nothing, put in what stands
// for an element of a page, as far as React reads one that it puts nothing in.
import { act, createElement, type ReactElement } from "react";
import { createRoot } from "react-dom/client";
import { vi } from "vitest";

/** Does nothing, since no event comes to a page that is not there. */
function listen(): void {
  // nothing is listened to
}

/** Returns what stands for the element that a page is drawn in. */
function element(): object {
  return {
    nodeType: 1,
    tagName: "DIV",
    namespaceURI: "http://www.w3.org/1999/xhtml",
    ownerDocument: { nodeType: 9, addEventListener: listen },
    addEventListener: listen,
  };
}

/** The hook has given nothing, since it was not drawn. */
class NotDrawn extends Error {}

/** Does something that changes what a hook holds, and draws until nothing is left to draw. */
export async function does(something: () => void): Promise<void> {
  await act(async () => {
    something();
    await Promise.resolve();
  });
}

/** Waits for something by which what React drew may change, and draws once it is over until nothing is left to draw. */
export async function meanwhile(something: () => Promise<void>): Promise<void> {
  await act(something);
}

/**
 * Returns what has React draw a page that puts nothing in its element, and draw it again each time it is called. It
 * sets two globals for React, which the test puts back as it ends: that its changes are made by `does` or
 * `meanwhile`, and a window with no frame.
 */
export function drawing(): (page: ReactElement) => Promise<void> {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("window", { HTMLIFrameElement: Object });
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- it stands for an element, as far as React reads one
  const root = createRoot(element() as HTMLElement);
  return (page) =>
    does(() => {
      root.render(page);
    });
}

/** A hook that runs: its value as it was last drawn, and what runs it again with something else. */
export interface Running<Given, Value> {
  readonly now: () => Value;
  readonly give: (next: Given) => Promise<void>;
}

/** Runs a hook with what it is first given, by what `drawing` returns, whose two globals the test puts back as it ends. */
export async function running<Given, Value>(
  hook: (given: Given) => Value,
  first: Given,
): Promise<Running<Given, Value>> {
  const draws = drawing();
  const values: Value[] = [];
  /** Keeps what the hook gives, and draws nothing. */
  function Runs({ given }: { readonly given: Given }): null {
    values.push(hook(given));
    return null;
  }
  const give = (given: Given): Promise<void> => draws(createElement(Runs, { given }));
  await give(first);
  const now = (): Value => {
    const last = values.at(-1);
    if (last === undefined) {
      throw new NotDrawn();
    }
    return last;
  };
  return { now, give };
}
