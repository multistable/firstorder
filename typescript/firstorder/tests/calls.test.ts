// SPDX-License-Identifier: Apache-2.0
// The calls against the document of the endpoints that they are written from: each endpoint of the
// repository's that takes a token has one, and a document placed in a folder of its own is written
// as it says, or refused. What a call sends, and what answers it, is held against the built program, by the tests
// of `crates/hosts/firstorder`.
import { readdir, readFile, writeFile } from "node:fs/promises";

import { expect, test } from "vitest";

import { called, generate } from "../generate.ts";
import { header, placed, SIGHTING } from "./placed.ts";

/** The repository's root. */
const ROOT = new URL("../../../", import.meta.url);

/** Returns what each match of a pattern in a text holds in its one group. */
function matched(text: string, pattern: RegExp): string[] {
  return [...text.matchAll(pattern)].map(([, found]) => found ?? "");
}

/** A body or an answer that is the root of the contract `seen.json`. */
const seen = { content: { "application/json": { schema: { $ref: "seen.json" } } } };

/** An endpoint in the form of those that the program publishes. */
const EDIT = {
  operationId: "deals.hand-back",
  description: "Hands a deal back.",
  security: [{ laptop: ["deal.hand-back"] }, { "sign-in": ["deal.hand-back"] }],
  parameters: [
    { $ref: "#/components/parameters/deal" },
    { $ref: "#/components/parameters/dry-run" },
    { $ref: "#/components/parameters/key" },
  ],
  requestBody: seen,
  responses: { "200": seen },
};

/** Returns a document of one path, `/deals/{deal}`, whose method `post` is the endpoint given. */
function document(endpoint: unknown): Record<string, unknown> {
  return {
    openapi: "3.1.0",
    paths: { "/deals/{deal}": { post: endpoint } },
    components: {
      parameters: {
        deal: {
          name: "deal",
          in: "path",
          required: true,
          description: "The deal.",
          schema: { type: "string" },
        },
        "dry-run": {
          name: "dry-run",
          in: "query",
          description: "How often it is tried.",
          schema: { type: "integer" },
        },
        key: {
          name: "idempotency-key",
          in: "header",
          required: true,
          description: "The key.",
          schema: { type: "string" },
        },
      },
    },
  };
}

/**
 * Each endpoint that the program publishes has a call in the TypeScript client, in the module of its collection or in that of its commands, but the one that no token opens, which is named here so that another is seen.
 *
 * Scenario: the endpoints of `contracts/api.json` are listed by their names, and those whose `security` is an empty list, beside the functions that the committed modules of `src/api/` declare, those of a collection's commands under the collection's name.
 *
 * Expected behavior:
 * - `deliveries.receive` alone lists no security;
 * - each other endpoint has the function of its name, `cards.read` that of `read` in `cards.ts` and `cards.hand-back` that of `handBack` in `cards-commands.ts` or in the next module of the commands, and no module declares another;
 * - there are endpoints.
 */
test("each endpoint that the program publishes has a call", async () => {
  const api = await readFile(new URL("contracts/api.json", ROOT), "utf8");
  const tokenless = matched(
    api,
    /"operationId": "([^"]+)",\n *"description": "[^\n]+",\n *"security": \[\]/gu,
  );
  const names = matched(api, /"operationId": "([^"]+)"/gu)
    .filter((name) => !tokenless.includes(name))
    .map((name) => name.replaceAll(/-(.)/gu, (_whole, first: string) => first.toUpperCase()));

  const folder = new URL("typescript/firstorder/src/api/", ROOT);
  const modules = await Promise.all(
    (await readdir(folder)).map(async (file) => {
      const text = await readFile(new URL(file, folder), "utf8");
      const functions = matched(text, /^export function (\w+)/gmu);
      return functions.map(
        (name) => `${file.replace(/(?:-commands(?:-\d+)?)?\.ts$/u, "")}.${name}`,
      );
    }),
  );

  expect(tokenless).toEqual(["deliveries.receive"]);
  expect(modules.flat().toSorted()).toEqual(names.toSorted());
  expect(names.length).toBeGreaterThan(0);
});

/**
 * The committed calls are what the document of the endpoints says now.
 *
 * Scenario: the calls are written again from the committed document.
 *
 * Expected behavior:
 * - each module is the committed one, to the byte.
 */
test("the committed calls are what the document says", async () => {
  const modules = await called();

  const committed = await Promise.all(
    modules.map(([path]) => readFile(new URL(path, ROOT), "utf8")),
  );
  expect(committed).toEqual(modules.map(([, text]) => text));
});

/**
 * A call takes what its endpoint's document lists, each by the type of its contract, and sends each where the document says.
 *
 * Scenario: the calls of a document of one endpoint are written, which has a parameter in its path, one in its query that may be left out, one in a header, and a body and an answer of another contract's root.
 *
 * Expected behavior:
 * - the parameters' module declares a type for each, the one that may be left out as an optional field;
 * - the collection's module holds the call, named for its act, whose comment says what it does and the permission that it asks.
 */
test("a call is written from what its endpoint's document lists", async () => {
  const place = await placed({ "seen.json": SIGHTING, "api.json": document(EDIT) });

  const [parameters, deals] = await called(place);

  expect(parameters).toEqual([
    "calls/parameters.ts",
    `${header("api.json")}
/** The deal. */
export interface Deal {
  deal: string;
}

/** How often it is tried. */
export interface DryRun {
  dryRun?: number;
}

/** The key. */
export interface Key {
  key: string;
}
`,
  ]);
  expect(deals).toEqual([
    "calls/deals.ts",
    `${header("api.json")}
import type * as seen from "../contracts/seen.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Hands a deal back. It asks the permission \`deal.hand-back\`. */
export function handBack(
  credentials: Credentials,
  at: parameters.Deal & parameters.DryRun & parameters.Key,
  body: seen.Seen,
): Promise<seen.Seen> {
  return send(credentials, {
    method: "POST",
    path: "/deals/{deal}",
    parts: { deal: at.deal },
    headers: { "idempotency-key": at.key },
    query: { "dry-run": at.dryRun },
    body,
  });
}
`,
  ]);
});

/**
 * The commands of a collection stand in a module of their own, which the collection's module passes on.
 *
 * Scenario: the calls are written of a document that has a command of the deals, whose body the contract `commands.json` states, and, in turn, a read of the deals too and nothing else.
 *
 * Expected behavior:
 * - the module of the commands declares the command's function, and the collection's does not;
 * - the collection's module declares the read's function where there is one, and gives each of the commands in both cases.
 */
test.each([
  [
    "with a read",
    { get: { ...EDIT, operationId: "deals.read", requestBody: undefined } },
    ["read"],
  ],
  ["alone", {}, []],
])("a collection's commands %s stand in a module of their own", async (_case, others, own) => {
  const body = { content: { "application/json": { schema: { $ref: "commands.json" } } } };
  const post = { ...EDIT, requestBody: body };
  const place = await placed({
    "seen.json": SIGHTING,
    "commands.json": { ...SIGHTING, title: "Commands" },
    "api.json": { ...document(EDIT), paths: { "/deals/{deal}": { post, ...others } } },
  });

  const modules = await called(place);

  const declared = modules.map(([path, text]) => [
    path,
    matched(text, /^export function (\w+)/gmu),
  ]);
  expect(declared).toEqual([
    ["calls/parameters.ts", []],
    ["calls/deals-commands.ts", ["handBack"]],
    ["calls/deals.ts", own],
  ]);
  expect(modules.at(-1)?.[1]).toContain('\nexport * from "./deals-commands.ts";\n');
});

/**
 * The commands past what one module holds stand in the next, and the collection's module passes on each.
 *
 * Scenario: the calls are written of a document of thirty-one commands of the deals, `act-1` to `act-31`, each at a path of its own.
 *
 * Expected behavior:
 * - the first module of the commands declares the first thirty, in their order, and the second the last;
 * - the collection's module gives those of both.
 */
test("a collection's commands past what a module holds stand in the next", async () => {
  const body = { content: { "application/json": { schema: { $ref: "commands.json" } } } };
  const acts = Array.from({ length: 31 }, (_none, at) => at + 1);
  const paths = Object.fromEntries(
    acts.map((n) => [
      `/deals/{deal}/${n}`,
      { post: { ...EDIT, operationId: `deals.act-${n}`, requestBody: body } },
    ]),
  );
  const place = await placed({
    "seen.json": SIGHTING,
    "commands.json": { ...SIGHTING, title: "Commands" },
    "api.json": { ...document(EDIT), paths },
  });

  const modules = await called(place);

  const declared = modules
    .slice(1, 3)
    .map(([path, text]) => [path, matched(text, /^export function (\w+)/gmu)]);
  expect(declared).toEqual([
    ["calls/deals-commands.ts", acts.slice(0, 30).map((n) => `act${n}`)],
    ["calls/deals-commands-2.ts", ["act31"]],
  ]);
  expect(modules.at(-1)?.[1]).toContain(
    '\nexport * from "./deals-commands.ts";\nexport * from "./deals-commands-2.ts";\n',
  );
});

/**
 * A call whose endpoint answers lines gives them one by one, and is carried by `lines`.
 *
 * Scenario: the calls of a document of one endpoint are written, whose result is lines of another contract's root and whose refusal is one object of it.
 *
 * Expected behavior:
 * - the call answers the lines, given one by one, or the refusal, and the module imports `lines` alone of what carries a call.
 */
test("a call for lines gives them one by one", async () => {
  const schema = { $ref: "seen.json" };
  const endpoint = {
    ...EDIT,
    responses: { "200": { content: { "application/x-ndjson": { schema } } }, default: seen },
  };
  const place = await placed({ "seen.json": SIGHTING, "api.json": document(endpoint) });

  const text = new Map(await called(place)).get("calls/deals.ts");

  expect(text).toContain('import { type Credentials, lines } from "../send.ts";\n');
  expect(text).toContain("): Promise<AsyncGenerator<seen.Seen, void> | seen.Seen> {\n");
  expect(text).toContain("  return lines(credentials, {\n");
});

/**
 * A call of an endpoint that lists no parameter takes the credentials alone, and its module imports no parameters.
 *
 * Scenario: the calls of a document of one endpoint are written, whose path has no part to fill, and which lists no parameter and takes no body.
 *
 * Expected behavior:
 * - the function takes the credentials and nothing else, and says that nothing fills its path;
 * - the module does not name the parameters' own.
 */
test("a call of an endpoint that lists no parameter takes the credentials alone", async () => {
  const { operationId, description, security, responses } = EDIT;
  const get = { operationId, description, security, responses };
  const place = await placed({
    "seen.json": SIGHTING,
    "api.json": { ...document(EDIT), paths: { "/deal": { get } } },
  });

  const [, deals] = await called(place);

  expect(deals).toEqual([
    "calls/deals.ts",
    `${header("api.json")}
import type * as seen from "../contracts/seen.ts";
import { type Credentials, send } from "../send.ts";

/** Hands a deal back. It asks the permission \`deal.hand-back\`. */
export function handBack(credentials: Credentials): Promise<seen.Seen> {
  return send(credentials, { method: "GET", path: "/deal", parts: {} });
}
`,
  ]);
});

/**
 * A call of an endpoint that asks several permissions says each, in the order in which the endpoint asks them, once, whichever credential opens it.
 *
 * Scenario: the calls of a document of one endpoint are written, which three credentials open, and which asks the same three permissions of each.
 *
 * Expected behavior:
 * - the call's comment is the endpoint's own sentence, and then the three permissions, in the document's order.
 */
test("a call says each permission that its endpoint asks", async () => {
  const asks = ["deal.read", "deal.hand-back", "book.read"];
  const security = [{ laptop: asks }, { automation: asks }, { "sign-in": asks }];
  const place = await placed({
    "seen.json": SIGHTING,
    "api.json": document({ ...EDIT, security }),
  });

  const [, deals] = await called(place);

  expect(deals?.[1]).toContain(
    "\n/** Hands a deal back. It asks the permissions `deal.read`, `deal.hand-back` and `book.read`, in this order. */\nexport function handBack(",
  );
});

/**
 * The call of an endpoint that a pool's token opens says what the document says of it, and no permission, since it asks none.
 *
 * Scenario: the calls of a document of one endpoint are written, which names the scheme of a pool's token, with an empty list.
 *
 * Expected behavior:
 * - the call's comment is the endpoint's own sentence.
 */
test("a call by a pool's token asks no permission", async () => {
  const place = await placed({
    "seen.json": SIGHTING,
    "api.json": document({ ...EDIT, security: [{ pool: [] }] }),
  });

  const [, deals] = await called(place);

  expect(deals?.[1]).toContain("\n/** Hands a deal back. */\nexport function handBack(");
});

/**
 * The call of an endpoint that an attempt's token opens says what the document says of it, and no permission, since it asks none.
 *
 * Scenario: the calls of a document of one endpoint are written, which names the scheme of an attempt's token, with an empty list.
 *
 * Expected behavior:
 * - the call's comment is the endpoint's own sentence.
 */
test("a call by an attempt's token asks no permission", async () => {
  const place = await placed({
    "seen.json": SIGHTING,
    "api.json": document({ ...EDIT, security: [{ attempt: [] }] }),
  });

  const [, deals] = await called(place);

  expect(deals?.[1]).toContain("\n/** Hands a deal back. */\nexport function handBack(");
});

/**
 * An endpoint that takes no token has no call, since a forge alone calls it, and a collection of such endpoints alone has no module.
 *
 * Scenario: the calls of a document of two endpoints are written, the second of another collection, whose `security` is an empty list.
 *
 * Expected behavior:
 * - the parameters' module is written, and that of the first endpoint's collection, and no other.
 */
test("an endpoint that takes no token has no call", async () => {
  const told = { ...EDIT, operationId: "deliveries.receive", security: [] };
  const paths = { "/deals/{deal}": { post: EDIT }, "/deliveries": { post: told } };
  const place = await placed({
    "seen.json": SIGHTING,
    "api.json": { ...document(EDIT), paths },
  });

  const modules = await called(place);

  expect(modules.map(([path]) => path)).toEqual(["calls/parameters.ts", "calls/deals.ts"]);
});

/**
 * What the document says in a form that the generator does not read fails, and is never left out of a call.
 *
 * Scenario: the calls are written of an endpoint with, in turn, a parameter of its own that no component holds, one that the document does not define, a body that is no JSON, an answer whose shape is written in place, no name, no word on what it asks, a scheme that the generator does not know, two schemes at once, a permission asked of a pool's token, and of an attempt's, and a permission asked of one credential and not of another.
 *
 * Expected behavior:
 * - each fails, and says the endpoint and what of it was not read.
 */
test.each([
  ["a parameter of `POST /deals/{deal}`", { parameters: [{ name: "deal", in: "path" }] }],
  ["which it does not define", { parameters: [{ $ref: "#/components/parameters/other" }] }],
  [
    "the shape of the body of `POST /deals/{deal}`",
    { requestBody: { content: { "text/plain": {} } } },
  ],
  [
    "the shape of the answer `200` of `POST /deals/{deal}`",
    { responses: { "200": { content: { "application/json": { schema: { type: "object" } } } } } },
  ],
  ["the name of `POST /deals/{deal}`", { operationId: undefined }],
  ["does not say what `POST /deals/{deal}` asks", { security: undefined }],
  ["does not say what `POST /deals/{deal}` asks of", { security: [{ other: [] }] }],
  ["not say what `POST /deals/{deal}` asks of its", { security: [{ laptop: [], pool: [] }] }],
  ["what `POST /deals/{deal}` asks of its caller", { security: [{ pool: ["deal.hand-back"] }] }],
  ["`POST /deals/{deal}` asks of its caller", { security: [{ attempt: ["deal.hand-back"] }] }],
  ["asks of its caller", { security: [{ laptop: ["deal.hand-back"] }, { automation: [] }] }],
])("a form that is not read is refused: %s", async (words, changed) => {
  const place = await placed({
    "seen.json": SIGHTING,
    "api.json": document({ ...EDIT, ...changed }),
  });

  await expect(called(place)).rejects.toThrow(words);
});

/**
 * The generator keeps the folder of the calls as it keeps that of the types: it writes each module, finds one that is stale, and removes one that no endpoint is of.
 *
 * Scenario: the modules of a document are written twice; then the calls' module is changed by hand, and a module of another name is put beside it, and both are checked, then written again.
 *
 * Expected behavior:
 * - the first run writes the types, the parameters and the calls, and the second nothing;
 * - the check names the two as stale, and the last run writes the one and removes the other.
 */
test("a call's module that is stale or left over is found", async () => {
  const place = await placed({ "seen.json": SIGHTING, "api.json": document(EDIT) });
  const exit = process.exitCode;

  const first = await generate(false, place);
  const second = await generate(false, place);
  await writeFile(new URL("calls/deals.ts", place.root), "// Changed.\n");
  await writeFile(new URL("calls/gone.ts", place.root), "// Left over.\n");
  const checked = await generate(true, place);
  process.exitCode = exit;
  const last = await generate(false, place);

  expect(first).toEqual([
    "wrote modules/seen.ts",
    "wrote calls/parameters.ts",
    "wrote calls/deals.ts",
  ]);
  expect(second).toEqual([]);
  expect(checked.map((line) => line.split(":")[0])).toEqual([
    "stale calls/deals.ts",
    "stale calls/gone.ts",
  ]);
  expect(last).toEqual(["wrote calls/deals.ts", "removed calls/gone.ts"]);
});
