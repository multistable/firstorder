// SPDX-License-Identifier: Apache-2.0
// What the TypeScript client sends of its caller, and what it does with a call that no envelope of
// the server's answers, over a listener of the loopback that answers what no server of ours would.
// What the server itself answers is held against the built program, by the tests of
// `crates/hosts/firstorder`, which run `call.ts`.
import { createServer, type IncomingMessage, type RequestListener, type Server } from "node:http";

import { expect, onTestFinished, test } from "vitest";

import { read } from "../src/api/cards.ts";
import { read as readFeed } from "../src/api/feed.ts";
import { type Credentials, lines, send, Unanswered } from "../src/send.ts";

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

/** The lines of a page of the feed: an item with a letter of two bytes, one of a later line, and the end, which says that the log was read past both. */
const PAGE = [
  { item: { seq: 1, kind: "note.added", payload: { text: "Caf\u00E9" } } },
  { item: { seq: 4, kind: "card.moved" } },
  { end: { why: "limit", after: 9 } },
];

/** Returns lines as a server writes them, each one object of JSON ended by a line feed. */
function written(page: unknown[]): Buffer {
  return Buffer.from(page.map((line) => `${JSON.stringify(line)}\n`).join(""));
}

/** Listens as `hearing` does, and answers each request with lines, in the pieces given, each sent once the one before it went; then ends the answer, or breaks the connection off. */
function streaming(pieces: Buffer[], broken: boolean): Promise<Listener> {
  return hearing((_request, response) => {
    response.writeHead(200, { "content-type": "application/x-ndjson" });
    void (async (): Promise<void> => {
      for (const piece of pieces) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- each piece waits for the one before it
        await new Promise((sent) => {
          response.write(piece, sent);
        });
      }
      if (broken) {
        response.destroy();
      } else {
        response.end();
      }
    })();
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

/** Returns the lines that a page of the feed gives, and what its reading fails with, where it does. */
async function gathered(
  credentials: Credentials,
): Promise<{ given: unknown[]; failed: Unanswered | undefined }> {
  const page = await readFeed(credentials, { org: "local" });
  if ("ok" in page) {
    throw new Error("the call was refused");
  }
  const given: unknown[] = [];
  let failed: Unanswered | undefined;
  try {
    for await (const line of page) {
      given.push(line);
    }
  } catch (error) {
    if (!(error instanceof Unanswered)) {
      throw error;
    }
    failed = error;
  }
  return { given, failed };
}

/**
 * An answer that is lines is given line by line, each whole however the bytes of the answer arrive, up to its end.
 *
 * Scenario: a page of the feed of two items and an end, one item with a letter of two bytes, is read from a listener that answers it whole, and from one that sends each of its bytes alone.
 *
 * Expected behavior:
 * - each reading gives the three lines, in their order, and does not fail.
 */
test("lines are given whole however they arrive", async () => {
  const bytes = written(PAGE);
  const each = Array.from(bytes, (byte) => Buffer.from([byte]));

  const pages = await Promise.all(
    [[bytes], each].map(async (pieces) => {
      const { credentials } = await streaming(pieces, false);
      return gathered(credentials);
    }),
  );

  expect(pages).toEqual([
    { given: PAGE, failed: undefined },
    { given: PAGE, failed: undefined },
  ]);
});

/**
 * The end of a page is given at once, and its answer is then read to its close, whatever comes of it after that line.
 *
 * Scenario: a listener sends a page of the feed whole with an item after its end, all at once, and leaves its answer open. Once the page's three lines were given, the reader asks for more, and a card is read from another listener meanwhile; then the answer ends, or sends a second end and an item and ends, or breaks the connection off.
 *
 * Expected behavior:
 * - the three lines are given while the answer is open;
 * - the reading is done once the answer closed, and no sooner;
 * - it gives nothing more, and does not fail.
 */
test.each<[how: string, closes: (answer: Parameters<RequestListener>[1]) => unknown]>([
  ["ends", (answer) => answer.end()],
  ["sends more lines", (answer) => answer.end(written([PAGE[2], PAGE[0]]))],
  ["breaks off", (answer) => answer.destroy()],
])("an answer that %s after its end is read to its close", async (_how, closes) => {
  const open = Promise.withResolvers<Parameters<RequestListener>[1]>();
  const { credentials } = await hearing((_request, answer) => {
    answer.writeHead(200, { "content-type": "application/x-ndjson" });
    answer.write(written([...PAGE, PAGE[0]]));
    open.resolve(answer);
  });
  const other = await listening(200, {}, JSON.stringify(ENVELOPE));
  const page = await lines<unknown, never>(credentials, { method: "GET", path: "/v1", parts: {} });

  const given = [await page.next(), await page.next(), await page.next()];
  const order: string[] = [];
  const rest = page.next().finally(() => {
    order.push("read");
  });
  await read(other.credentials, { org: "local", card: "FO-1" });
  order.push("closed");
  closes(await open.promise);

  await expect(rest).resolves.toEqual({ done: true, value: undefined });
  expect(order).toEqual(["closed", "read"]);
  expect(given.map(({ value }) => value)).toEqual(PAGE);
});

/**
 * Lines that break off before their end are told from a page that ended, and what was read of them stands.
 *
 * Scenario: a page of the feed is read from three listeners that send its two items and no end: one ends the answer there, one breaks the connection off, and one ends it within the line of the end.
 *
 * Expected behavior:
 * - the readings of the two answers that end give the two items, and that of the connection that breaks off gives those of them that arrived before the break, none where the break came first;
 * - each then fails as unanswered, with the status 200.
 */
test("lines that break off before their end are unanswered", async () => {
  const items = written(PAGE.slice(0, 2));
  const within = written(PAGE).subarray(0, -4);

  const pages = await Promise.all(
    [
      { sent: items, broken: false },
      { sent: items, broken: true },
      { sent: within, broken: false },
    ].map(async ({ sent, broken }) => {
      const { credentials } = await streaming([sent], broken);
      return gathered(credentials);
    }),
  );

  const [ended, broken = [], cut] = pages.map(({ given }) => given);
  expect([ended, cut]).toEqual([PAGE.slice(0, 2), PAGE.slice(0, 2)]);
  expect(broken).toEqual(PAGE.slice(0, broken.length));
  expect(pages.map(({ failed }) => failed?.status)).toEqual([200, 200, 200]);
});

/**
 * A line that is no JSON is told from lines that break off, and what was read before it stands.
 *
 * Scenario: a page of the feed is read from two listeners that send its first item, then a line, and then its end: the line of one is empty, and that of the other a gateway's words.
 *
 * Expected behavior:
 * - each reading gives the first item alone;
 * - each then fails as unanswered, with the status 200, in words that say that a line is no JSON, and with the failure to read it as its cause.
 */
test("a line that is no JSON is told as that", async () => {
  const [first, end] = [written(PAGE.slice(0, 1)), written(PAGE.slice(2))];

  const pages = await Promise.all(
    ["\n", "upstream timed out\n"].map(async (line) => {
      const { credentials } = await streaming([first, Buffer.from(line), end], false);
      return gathered(credentials);
    }),
  );

  for (const { given, failed } of pages) {
    expect(given).toEqual(PAGE.slice(0, 1));
    expect([failed?.status, failed?.message]).toEqual([
      200,
      "A line of what answered the call is no JSON.",
    ]);
    expect(failed?.cause).toBeInstanceOf(Error);
  }
});

/**
 * Lines are known by their media type, whatever parameters a gateway adds to it.
 *
 * Scenario: a page of the feed is read from two listeners that answer it whole, whose media type is followed by a `charset`, after a space in one of them.
 *
 * Expected behavior:
 * - each reading gives the page's three lines, and does not fail.
 */
test("lines are known whatever parameters their media type has", async () => {
  const pages = await Promise.all(
    ["application/x-ndjson; charset=utf-8", "application/x-ndjson ;charset=utf-8"].map(
      async (media) => {
        const { credentials } = await listening(
          200,
          { "content-type": media },
          written(PAGE).toString(),
        );
        return gathered(credentials);
      },
    ),
  );

  expect(pages).toEqual([
    { given: PAGE, failed: undefined },
    { given: PAGE, failed: undefined },
  ]);
});

/**
 * A call whose endpoint answers lines brings back a refusal as an answer, and what is neither is no answer of the server's.
 *
 * Scenario: a page of the feed of one card is asked for after the line 4, from a listener that answers a refusal's envelope with 422, and from one that answers a page of HTML with 502.
 *
 * Expected behavior:
 * - the first is the envelope, and the listener heard the line and the card in the query;
 * - the second fails as unanswered, with the status 502.
 */
test("a refusal of a call for lines is an answer", async () => {
  const refusal = { command: "feed", ok: false, error: { code: "bad_request" }, next_actions: [] };
  const refusing = await listening(422, {}, JSON.stringify(refusal));
  const page = await listening(502, {}, "<html>Bad gateway</html>");

  const answer = await readFeed(refusing.credentials, { org: "local", after: 4, ofCard: "c1" });
  const failed = await unanswered(readFeed(page.credentials, { org: "local" }));

  expect(answer).toEqual(refusal);
  expect(refusing.heard.map(({ url }) => url)).toEqual(["/v1/orgs/local/feed?after=4&card=c1"]);
  expect(failed.status).toBe(502);
});

/**
 * A caller that gives no token is answered as any other, and its request has no `authorization` header, whether an envelope or lines answer it.
 *
 * Scenario: by credentials that hold an address and no token, a card is read from a listener that answers an envelope, and a page of the feed from one that answers its lines.
 *
 * Expected behavior:
 * - the envelope is returned, and the page's three lines are given;
 * - each listener heard one request, which has no `authorization` header.
 */
test("a caller with no token sends no authorization", async () => {
  const card = await listening(200, {}, JSON.stringify(ENVELOPE));
  const feed = await streaming([written(PAGE)], false);

  const answer = await read({ url: card.credentials.url }, { org: "local", card: "FO-1" });
  const page = await gathered({ url: feed.credentials.url });

  expect(answer).toEqual(ENVELOPE);
  expect(page).toEqual({ given: PAGE, failed: undefined });
  const heard = [card.heard, feed.heard].map((requests) =>
    requests.map(({ headers }) => headers.authorization),
  );
  expect(heard).toEqual([[undefined], [undefined]]);
});

/**
 * An `authorization` that a call names among its own headers is never sent, since the credentials alone say who calls.
 *
 * Scenario: three calls, whose own headers name `authorization` in small letters, with a capital and in capitals, are each made for an envelope and for lines, by credentials with no token to one listener, and by credentials with one to another.
 *
 * Expected behavior:
 * - none of the six requests with no token has an `authorization` header;
 * - each of the six with a token has the token's alone.
 */
test("a call's own authorization is never sent", async () => {
  const bare = await listening(200, {}, JSON.stringify(ENVELOPE));
  const signed = await listening(200, {}, JSON.stringify(ENVELOPE));
  const calls = ["authorization", "Authorization", "AUTHORIZATION"].map((name) => ({
    method: "GET",
    path: "/v1",
    parts: {},
    headers: { [name]: "Bearer its-own" },
  }));

  await Promise.all(
    [{ url: bare.credentials.url }, signed.credentials].flatMap((credentials) =>
      calls.flatMap((call) => [send(credentials, call), lines(credentials, call)]),
    ),
  );

  const [without, by] = [bare, signed].map(({ heard }) =>
    heard.map(({ headers }) => headers.authorization),
  );
  expect(without).toEqual([undefined, undefined, undefined, undefined, undefined, undefined]);
  expect(by).toEqual(Array.from({ length: 6 }, () => "Bearer fo_laptop_made-up"));
});
