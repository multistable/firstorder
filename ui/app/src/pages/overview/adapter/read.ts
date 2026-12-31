// SPDX-License-Identifier: Apache-2.0
// What Overview's adapter reads of the server, before any of it is a fact of the page's: the open cards,
// to the end of their list.
import * as cards from "firstorder/api/cards";
import type { ListedCard } from "firstorder/contracts/cards-page";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import { written } from "../../../shell/calls.ts";

/**
 * Reads every open card that the list has for the reader, a page of it at a time, or gives the refusal of the
 * page that was refused. The server leaves out a card that they may not read, and one on a board that the
 * policy hides. It fails with the client's `Unanswered` where a call has no answer.
 */
export async function openCards(
  credentials: Credentials,
  org: string,
): Promise<ListedCard[] | RefusalDrawn> {
  const open: ListedCard[] = [];
  let after: string | undefined;
  do {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says after which card the next one begins
    const page = await cards.list(credentials, {
      org,
      ...(after === undefined ? {} : { afterCard: after }),
    });
    if (!page.ok) {
      return written(page);
    }
    open.push(...page.result.items);
    ({ after } = page.result);
  } while (after !== undefined);
  return open;
}
