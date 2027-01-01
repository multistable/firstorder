// SPDX-License-Identifier: Apache-2.0
// What every page that is kept right reads of its reader: who they are, as the bar says it, where the log of
// their organisation stands, and the asks that wait for them, to the end of their list.
import * as asks from "firstorder/api/asks";
import * as caller from "firstorder/api/caller";
import type { Waiting } from "firstorder/contracts/asks-page";
import type { CallerView } from "firstorder/contracts/caller";
import type { Credentials } from "firstorder/send";
import type { RefusalDrawn } from "firstorder-kit/refusal";

import type { Calls } from "./again.ts";
import { answered, inTime, isRefused, written } from "./calls.ts";
import type { FramePort } from "./port.ts";

/** Reads who reads the page, or gives the refusal. */
async function readCaller(credentials: Credentials): Promise<CallerView | RefusalDrawn> {
  const answer = await inTime(caller.read(credentials));
  return answer.ok ? answer.result : written(answer);
}

/** Reads the number of the log's last line, by a page of one ask, or gives the refusal. */
async function readPlace(
  credentials: Credentials,
  org: string,
): Promise<number | undefined | RefusalDrawn> {
  const page = await inTime(asks.list(credentials, { org, limit: 1 }));
  return page.ok ? page.result.place : written(page);
}

/** Reads everything that waits for the reader, a page of its list at a time, with where the log stood as the first was read; or gives the refusal of the page that was refused. */
export async function waitingOf(
  credentials: Credentials,
  org: string,
): Promise<
  { readonly waiting: readonly Waiting[]; readonly place: number | undefined } | RefusalDrawn
> {
  const first = await inTime(asks.list(credentials, { org }));
  if (!first.ok) {
    return written(first);
  }
  const waiting = [...first.result.items];
  let { after } = first.result;
  while (after !== undefined) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page says after which ask the next one begins
    const page = await inTime(asks.list(credentials, { org, afterAsk: after }));
    if (!page.ok) {
      return written(page);
    }
    waiting.push(...page.result.items);
    ({ after } = page.result);
  }
  return { waiting, place: first.result.place };
}

/** What the bar says of whoever reads a page. */
type Bar = Pick<FramePort, "organisation" | "reader" | "zone">;

/** Returns what the bar says of whoever reads the page: the organisation by its name, or else by its id, and the person by theirs, or else by their address. */
function frameOf({
  organisation: { id, name = id, zone },
  address,
  actor,
  name: reader = address ?? actor,
}: CallerView): Bar {
  return { organisation: name, reader, zone };
}

/**
 * Returns what a page has of its reader, for whom it `shows` its facts while nothing but that is read: those
 * facts of nobody yet; the organisation that the page was last read for, by its id, with what the bar says; and
 * the calls of the page that are of its reader alone. Once they are signed in no more `leave` is called, with the
 * organisation whose page it was, where that was ever known.
 */
export function readFor<Facts>(
  credentials: Credentials,
  leave: (organisation: string | undefined) => void,
  shows: (org: string, frame: Bar) => Facts,
): {
  readonly first: Facts;
  readonly reader: () => { readonly org: string; readonly frame: Bar };
  readonly calls: Pick<Calls<Facts>, "who" | "place" | "signedOut">;
} {
  let org = "";
  let frame: Bar = { organisation: undefined, reader: undefined, zone: "UTC" };
  return {
    first: shows(org, frame),
    reader: () => ({ org, frame }),
    calls: {
      who: async () => {
        const read = await answered(readCaller(credentials));
        if (isRefused(read)) {
          return read;
        }
        org = read.organisation.id;
        frame = frameOf(read);
        return { whose: { organisation: org, actor: read.actor }, facts: shows(org, frame) };
      },
      place: () => answered(readPlace(credentials, org)),
      signedOut: () => {
        leave(org === "" ? undefined : org);
      },
    },
  };
}
