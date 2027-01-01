// SPDX-License-Identifier: Apache-2.0
// The boards that the reader of Overview may read, and how many open cards of each stand in each role, by the
// server's own counts.
import * as boards from "firstorder/api/boards";
import * as cards from "firstorder/api/cards";
import type { Board } from "firstorder/contracts/boards";
import type { CardsPage } from "firstorder/contracts/cards-page";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { inTime, written } from "../../../shell/calls.ts";

/** How many open cards of a list stand in each role that one stands in, over all of its pages. */
export type Columns = CardsPage["columns"];

/** A board that the page has a row for where a card of it is open. */
export interface BoardRead {
  readonly id: string;
  /** Its name, or its id where nobody gave it one. */
  readonly name: string;
  readonly columns: Columns;
}

/** Returns whether the policy hides a board, by its own word or by the default board's. */
function isHidden({ spec, defaults }: Board): boolean {
  return spec.hidden ?? defaults["hidden"]?.value === true;
}

/** Reads every board that the reader may read and that the policy does not hide, a page of their list at a time, or gives the refusal of the page that was refused. */
export async function shownBoards(
  credentials: Credentials,
  org: string,
): Promise<readonly Board[] | RefusalDrawn> {
  const all: Board[] = [];
  let after: string | undefined;
  do {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says after which board the next one begins
    const page = await inTime(
      boards.list(credentials, { org, ...(after === undefined ? {} : { afterId: after }) }),
    );
    if (!page.ok) {
      return written(page);
    }
    all.push(...page.result.items);
    ({ after } = page.result);
  } while (after !== undefined);
  return all.filter((board) => !isHidden(board));
}

/** Reads the counts of a board's open cards, or gives the refusal. They stand beside each page of the list, so that no more than one card is read. */
export async function counted(
  credentials: Credentials,
  org: string,
  { id, spec }: Board,
): Promise<BoardRead | RefusalDrawn> {
  const page = await inTime(cards.list(credentials, { org, ofBoard: id, limit: 1 }));
  return page.ok ? { id, name: spec.name ?? id, columns: page.result.columns } : written(page);
}

/** Returns whether a card of these counts is open. */
export function isAnyOpen(columns: Columns): boolean {
  return columns.some(({ cards: open }) => open > 0);
}

/** Returns whether the reader may read a card that is open, on whatever board that is not hidden, or gives the refusal. A guest is listed no board, and may read the cards that they reported or own all the same. */
export async function isAnyAtWork(
  credentials: Credentials,
  org: string,
): Promise<boolean | RefusalDrawn> {
  const page = await inTime(cards.list(credentials, { org, limit: 1 }));
  return page.ok ? isAnyOpen(page.result.columns) : written(page);
}
