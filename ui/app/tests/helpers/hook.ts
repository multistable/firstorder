// SPDX-License-Identifier: Apache-2.0
// A hook that React itself runs, with no browser: in a component that draws nothing, put in what stands
// for an element of a page, as far as React reads one that it puts nothing in.
import { act, createElement } from "react";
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

/** A hook that runs: its value as it was last drawn, and what runs it again with something else. */
export interface Running<Given, Value> {
  readonly now: () => Value;
  readonly give: (next: Given) => Promise<void>;
}

/**
 * Runs a hook with what it is first given. It sets two globals for React, which the test puts back as it
 * ends: that its changes are made by `does`, and a window with no frame.
 */
export async function running<Given, Value>(
  hook: (given: Given) => Value,
  first: Given,
): Promise<Running<Given, Value>> {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("window", { HTMLIFrameElement: Object });
  const values: Value[] = [];
  /** Keeps what the hook gives, and draws nothing. */
  function Runs({ given }: { readonly given: Given }): null {
    values.push(hook(given));
    return null;
  }
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- it stands for an element, as far as React reads one
  const root = createRoot(element() as HTMLElement);
  const give = (given: Given): Promise<void> =>
    does(() => {
      root.render(createElement(Runs, { given }));
    });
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
