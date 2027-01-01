// SPDX-License-Identifier: Apache-2.0
// The built app in the pinned browser, with answers that stand for the server's: for the tests beside it,
// which open a page that reads. Nothing listens: the browser's driver answers each request from here.
import {
  type Browser,
  built,
  confined,
  type Confinement,
  ORIGIN,
} from "firstorder-ui-tools/browser";

import type { Answers, Asked } from "../tests/helpers/card.ts";

/** What the app is built into. */
const FILES = new URL("../../bundle/files/", import.meta.url);

/** The built app, what its pages asked the server for, and what went wrong in them. */
export interface Served {
  readonly context: Awaited<ReturnType<typeof confined>>;
  readonly asked: Asked[];
  readonly wrong: string[];
}

/** Returns the status that an envelope comes with. The client reads the envelope, and a browser the status. */
function statusOf(answer: object): number {
  if (!("error" in answer)) {
    return 200;
  }
  return JSON.stringify(answer.error).includes('"not_signed_in"') ? 401 : 409;
}

/** Starts a context whose pages are the built app's, and whose calls are answered so: by an envelope, by the lines of a feed, or by nothing at all. Its window is a desk's, in light, where none is given. */
export async function served(
  browser: Browser,
  answers: Answers,
  {
    viewport = { width: 1440, height: 900 },
    theme = "light",
  }: Partial<Pick<Confinement, "viewport" | "theme">> = {},
): Promise<Served> {
  const asked: Asked[] = [];
  const wrong: string[] = [];
  const context = await confined(browser, {
    viewport,
    theme,
    answers: built(FILES, "index.html"),
    tell: (address) => {
      wrong.push(`asks for ${address}`);
    },
  });
  context.on("weberror", (thrown) => {
    wrong.push(thrown.error().message);
  });
  await context.route(`${ORIGIN}/v1/**`, async (route) => {
    const request = route.request();
    const one = {
      to: `${request.method()} ${request.url().slice(ORIGIN.length)}`,
      body: request.postDataJSON() as unknown,
      key: await request.headerValue("idempotency-key"),
    };
    asked.push(one);
    const answer = answers(one);
    if (answer === "nothing") {
      await route.abort();
    } else if (Array.isArray(answer)) {
      const body = answer.map((line) => `${JSON.stringify(line)}\n`).join("");
      await route.fulfill({ contentType: "application/x-ndjson", body });
    } else {
      await route.fulfill({ status: statusOf(answer), json: answer });
    }
  });
  return { context, asked, wrong };
}
