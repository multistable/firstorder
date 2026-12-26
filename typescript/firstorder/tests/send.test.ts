// SPDX-License-Identifier: Apache-2.0
// What the TypeScript client does with a call that no envelope of the server's answers, over a
// listener of the loopback that answers what no server of ours would. What the server itself answers
// is held against the built program, by the tests of `crates/hosts/firstorder`, which run `call.ts`.
import { createServer, type IncomingMessage, type RequestListener, type Server } from "node:http";

import { expect, onTestFinished, test } from "vitest";

import { read } from "../src/api/cards.ts";
import { type Credentials, send, Unanswered } from "../src/send.ts";

const TOKEN = "fo_laptop_made-up";

/** An envelope, which is all that a call reads of an answer. */
const ENVELOPE = { command: "card", args: {}, ok: true, result: {}, next_actions: [] };

/** Has a server listen on a port of the loopback that the system chooses, and returns how to call it. */
async function started(server: Server): Promise<Credentials> {
  await new Promise<void>((ready) => {
    server.listen(0, "127.0.0.1", ready);
  });
  const address = server.address();
  const port = typeof address === "object" ? address?.port : undefined;
  return { url: `http://127.0.0.1:${String(port)}`, token: TOKEN };
}

/** How to call a listener, and the requests that it heard. */
interface Listener {
  credentials: Credentials;
  heard: IncomingMessage[];
}

/** Listens on a port of the loopback until the test ends, and does with each request what it is told. */
async function hearing(answer: RequestListener): Promise<Listener> {
  const heard: IncomingMessage[] = [];
  const server = createServer((request, response) => {
    heard.push(request);
    answer(request, response);
  });
  const credentials = await started(server);
  onTestFinished(() => {
    server.closeAllConnections();
    server.close();
  });
  return { credentials, heard };
}

/** Listens as `hearing` does, and answers each request with the status, the headers and the text given. */
function listening(
  status: number,
  headers: Record<string, string>,
  text: string,
): Promise<Listener> {
  return hearing((_request, response) => {
    response.writeHead(status, headers).end(text);
  });
}

/** Returns what a call that has no answer fails with. */
async function unanswered(call: Promise<unknown>): Promise<Unanswered> {
  try {
    await call;
  } catch (error) {
    if (error instanceof Unanswered) {
      return error;
    }
    throw error;
  }
  throw new Error("the call was answered");
}

/**
 * A call is sent once to the address of its own endpoint, whatever its card's name holds, with the token in its header alone.
 *
 * Scenario: a card named by a text with a slash, a space, a question mark and a part `..` is read from a listener that answers an envelope, at an address that ends with a slash.
 *
 * Expected behavior:
 * - the envelope is returned;
 * - one request was heard, whose path holds the text escaped, as one part;
 * - its header holds the token, and its path does not.
 */
test("a call is sent once to its own endpoint", async () => {
  const { credentials, heard } = await listening(200, {}, JSON.stringify(ENVELOPE));

  const answer = await read(
    { ...credentials, url: `${credentials.url}/` },
    { org: "local", card: "../a b?c" },
  );

  expect(answer).toEqual(ENVELOPE);
  expect(heard.map(({ method, url }) => [method, url])).toEqual([
    ["GET", "/v1/orgs/local/cards/..%2Fa%20b%3Fc"],
  ]);
  expect(heard[0]?.headers.authorization).toBe(`Bearer ${TOKEN}`);
});

/**
 * An answer that sends the caller elsewhere is not followed, so the token goes to no other address.
 *
 * Scenario: a listener answers a read with a redirect to a second listener.
 *
 * Expected behavior:
 * - the call fails as unanswered, with the status 307;
 * - the first listener heard one request, and the second nothing.
 */
test("a redirect is not followed", async () => {
  const elsewhere = await listening(200, {}, JSON.stringify(ENVELOPE));
  const { credentials, heard } = await listening(307, { location: elsewhere.credentials.url }, "");

  const failed = await unanswered(read(credentials, { org: "local", card: "FO-1" }));

  expect(failed.status).toBe(307);
  expect(heard).toHaveLength(1);
  expect(elsewhere.heard).toEqual([]);
});

/**
 * What answers without an envelope is no answer of the server's, whatever its status.
 *
 * Scenario: a card is read from a listener that answers a page of HTML with 502, then from one that answers JSON that is no envelope with 200, in each of five forms: a list, null, an object with nothing in it, a result that says nothing of its command, and a success that holds no result.
 *
 * Expected behavior:
 * - each call fails as unanswered, with the status of what answered it;
 * - the listener that answers 502 heard one request, so the call was not tried again.
 */
test("an answer that is no envelope is told by its status", async () => {
  const page = await listening(502, {}, "<html>Bad gateway</html>");
  const failed = await unanswered(read(page.credentials, { org: "local", card: "FO-1" }));

  expect(failed.status).toBe(502);
  expect(page.heard).toHaveLength(1);
  const forms = [[], null, {}, { ok: true, result: {} }, { command: "card", ok: true }];
  const others = await Promise.all(
    forms.map(async (form) => {
      const { credentials } = await listening(200, {}, JSON.stringify(form));
      return unanswered(read(credentials, { org: "local", card: "FO-1" }));
    }),
  );
  expect(others.map(({ status }) => status)).toEqual([200, 200, 200, 200, 200]);
});

/**
 * A call that nothing answers fails without a status, and says why beside it.
 *
 * Scenario: a card is read at a port of the loopback whose listener has closed.
 *
 * Expected behavior:
 * - the call fails as unanswered, with no status and the failure below it as its cause.
 */
test("a call that nothing answers has no status", async () => {
  const server = createServer();
  const credentials = await started(server);
  await new Promise((closed) => {
    server.close(closed);
  });

  const failed = await unanswered(read(credentials, { org: "local", card: "FO-1" }));

  expect(failed.status).toBeUndefined();
  expect(failed.cause).toBeInstanceOf(Error);
});

/**
 * A call whose connection ends with no answer is not tried again, since what it asked may have been done.
 *
 * Scenario: a card is read from a listener that hears the request, and then ends the connection.
 *
 * Expected behavior:
 * - the call fails as unanswered, with no status and the failure below it as its cause;
 * - the listener heard one request.
 */
test("a call that is cut off is not tried again", async () => {
  const { credentials, heard } = await hearing((request) => {
    request.destroy();
  });

  const failed = await unanswered(read(credentials, { org: "local", card: "FO-1" }));

  expect(failed.status).toBeUndefined();
  expect(failed.cause).toBeInstanceOf(Error);
  expect(heard).toHaveLength(1);
});

/**
 * What no request can carry to its endpoint is not sent, and what the call fails with repeats none of it.
 *
 * Scenario: against one listener, a card is read whose name is `..`, then one whose name is `.`; then by a token that ends with a line; then a body is sent that JSON cannot write; last, a card is read at two addresses that hold a password, one that is no address and the listener's.
 *
 * Expected behavior:
 * - each fails as unanswered, with no status and no cause, in words that hold neither the token nor the password;
 * - the listener heard nothing.
 */
test("what no request can carry is not sent and not repeated", async () => {
  const { credentials, heard } = await listening(200, {}, JSON.stringify(ENVELOPE));
  const loop: { self?: unknown } = {};
  loop.self = loop;
  const at = { org: "local", card: "FO-1" };

  const failed = await Promise.all(
    [
      read(credentials, { ...at, card: ".." }),
      read(credentials, { ...at, card: "." }),
      read({ ...credentials, token: `${TOKEN}\nx: y` }, at),
      send(credentials, { method: "POST", path: "/v1", parts: {}, body: loop }),
      read({ ...credentials, url: "http://ada:sesame@[" }, at),
      read({ ...credentials, url: credentials.url.replace("//", "//ada:sesame@") }, at),
    ].map((call) => unanswered(call)),
  );

  for (const { status, cause, message } of failed) {
    expect([status, cause]).toEqual([undefined, undefined]);
    expect(message).not.toMatch(/fo_laptop|sesame/u);
  }
  expect(heard).toEqual([]);
});
