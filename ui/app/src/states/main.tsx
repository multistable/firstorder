// SPDX-License-Identifier: Apache-2.0
// The start of `states.html`: with no state named after `#`, the list of every state, which the check
// `screens` reads; with one, the page in it. A page's states are the export `states` of the file
// `states.tsx` in its own folder, so that no page's change writes another's.
import "firstorder-design-system/page.css";
import type { ReactNode } from "react";

import { start } from "../shell/start.ts";
import { NoState, type State } from "./state.ts";

const folders = import.meta.glob<{ readonly states: readonly State[] }>("../pages/*/states.tsx", {
  eager: true,
});
const states = Object.values(folders).flatMap((folder) => folder.states);

/** Draws the list of the states, each a link to it that names its board. */
function List(): ReactNode {
  return (
    <ul>
      {states.map(({ name, board }) => (
        <li key={name}>
          <a href={`#${name}`} data-board={board}>
            {name}
          </a>
        </li>
      ))}
    </ul>
  );
}

const named = location.hash.slice(1);
const state = states.find(({ name }) => name === named);
if (state === undefined && named !== "") {
  throw new NoState(`no page has the state \`${named}\``);
}
start(state === undefined ? <List /> : state.draw());
