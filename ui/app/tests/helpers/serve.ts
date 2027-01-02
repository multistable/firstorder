// SPDX-License-Identifier: Apache-2.0
// A server that answers the TypeScript client's calls in a test with no browser: `fetch` is given a
// function of the test's own, so nothing is sent.
import { vi } from "vitest";

import type { Answers, Asked } from "./card.ts";

/** Returns what gives each answer once, in their order, and none after them. */
export function inTurn(...answers: readonly ReturnType<Answers>[]): Answers {
  const left = [...answers];
  return () => left.shift() ?? "nothing";
}

/** Answers every call of the client's by a function, until the test ends, and returns what was asked. */
export function serve(answers: Answers): Asked[] {
  const all: Asked[] = [];
  vi.stubGlobal("fetch", async (request: Request) => {
    const { pathname, search } = new URL(request.url);
    const text = await request.text();
    const asked = {
      to: `${request.method} ${pathname}${search}`,
      body: text === "" ? undefined : (JSON.parse(text) as unknown),
      key: request.headers.get("idempotency-key"),
    };
    all.push(asked);
    const answer = answers(asked);
    if (answer === "nothing") {
      throw new TypeError("nothing listens");
    }
    return Array.isArray(answer)
      ? new Response(answer.map((one) => `${JSON.stringify(one)}\n`).join(""), {
          headers: { "content-type": "application/x-ndjson" },
        })
      : Response.json(answer);
  });
  return all;
}
