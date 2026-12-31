// SPDX-License-Identifier: Apache-2.0
// The calls against the document of the endpoints that they are written from: each endpoint of the
// repository's has one, and a document placed in a folder of its own is written as it says, or
// refused. What a call sends, and what answers it, is held against the built program, by the tests
// of `crates/hosts/firstorder`.
import { readdir, readFile, writeFile } from "node:fs/promises";

import { expect, onTestFinished, test, vi } from "vitest";

import { called, generate } from "../generate.ts";
import { header, placed, SIGHTING } from "./placed.ts";

/** The repository's root. */
const ROOT = new URL("../../../", import.meta.url);

/** Returns what each match of a pattern in a text holds in its one group. */
function matched(text: string, pattern: RegExp): string[] {
  return [...text.matchAll(pattern)].map(([, found]) => found ?? "");
}

/** Returns the name that a call or a field has of one of the document's: `handBack` of `hand-back`. */
function camel(name: string): string {
  return name.replaceAll(/-(.)/gu, (_whole, first: string) => first.toUpperCase());
}

/** A body or an answer that is the root of the contract `seen.json`. */
const seen = { content: { "application/json": { schema: { $ref: "seen.json" } } } };

/** An endpoint in the form of those that the program publishes. */
const EDIT = {
  operationId: "deals.hand-back",
  description: "Hands a deal back.",
  security: [{ token: ["deal.hand-back"] }],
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
 * Each endpoint that the program publishes has a call in the TypeScript client, in the module of its collection.
 *
 * Scenario: the endpoints of `contracts/api.json` are listed by their names, beside the functions that the committed modules of `src/api/` export.
 *
 * Expected behavior:
 * - each endpoint has the function of its name, `cards.hand-back` that of `handBack` in `cards.ts`, and no module exports another;
 * - there are endpoints.
 */
test("each endpoint that the program publishes has a call", async () => {
  const api = await readFile(new URL("contracts/api.json", ROOT), "utf8");
  const names = matched(api, /"operationId": "([^"]+)"/gu).map((name) => camel(name));

  const folder = new URL("typescript/firstorder/src/api/", ROOT);
  const modules = await Promise.all(
    (await readdir(folder)).map(async (file) => {
      const text = await readFile(new URL(file, folder), "utf8");
      const functions = matched(text, /^export function (\w+)/gmu);
      return functions.map((name) => `${file.replace(/\.ts$/u, "")}.${name}`);
    }),
  );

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
 * The calls of a collection that take the same parameters say once where they go, and a call that alone takes its parameters says it itself.
 *
 * Scenario: the calls of a document of three endpoints are written: two take a deal and a key, one of them with a body, and the third takes the deal alone.
 *
 * Expected behavior:
 * - the module holds one function that says where the calls go that take a deal and a key, named for the two, and each of the two calls names it;
 * - the third call reads as it does in a module of its own.
 */
test("the calls that take the same parameters say once where they go", async () => {
  const [deal, key] = ["deal", "key"].map((name) => ({ $ref: `#/components/parameters/${name}` }));
  const { requestBody, ...bare } = { ...EDIT, parameters: [deal, key] };
  const paths = {
    "/deals/{deal}": {
      get: { ...bare, operationId: "deals.read", parameters: [deal] },
      post: { ...bare, requestBody },
      delete: { ...bare, operationId: "deals.drop" },
    },
  };
  const place = await placed({
    "seen.json": SIGHTING,
    "api.json": { ...document(EDIT), paths },
  });

  const text = new Map(await called(place)).get("calls/deals.ts");

  expect(text).toBe(`${header("api.json")}
import type * as seen from "../contracts/seen.ts";
import { type Call, type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Returns where the calls go that take these parameters, and what they send there beside a body. */
function atDealKey(
  at: parameters.Deal & parameters.Key,
): Pick<Call, "headers" | "parts" | "query"> {
  return { parts: { deal: at.deal }, headers: { "idempotency-key": at.key } };
}

/** Hands a deal back. It asks the permission \`deal.hand-back\`. */
export function read(credentials: Credentials, at: parameters.Deal): Promise<seen.Seen> {
  return send(credentials, { method: "GET", path: "/deals/{deal}", parts: { deal: at.deal } });
}

/** Hands a deal back. It asks the permission \`deal.hand-back\`. */
export function handBack(
  credentials: Credentials,
  at: parameters.Deal & parameters.Key,
  body: seen.Seen,
): Promise<seen.Seen> {
  const path = "/deals/{deal}";
  return send(credentials, { method: "POST", path, ...atDealKey(at), body });
}

/** Hands a deal back. It asks the permission \`deal.hand-back\`. */
export function drop(
  credentials: Credentials,
  at: parameters.Deal & parameters.Key,
): Promise<seen.Seen> {
  const path = "/deals/{deal}";
  return send(credentials, { method: "DELETE", path, ...atDealKey(at) });
}
`);
});

/** What the document of the endpoints says of a request: each endpoint's name, its parameters and whether it takes a body, by its path and its method; and where each parameter goes, and under which name. */
interface Requests {
  paths: Record<
    string,
    Record<string, { operationId: string; parameters: { $ref: string }[]; requestBody?: unknown }>
  >;
  components: { parameters: Record<string, { name: string; in: string }> };
}

/** A call by its endpoint's name, what it is made at, with its body where it has one, and the request that the document says it sends: its method, its address, its headers and its body. */
interface Stated {
  name: string;
  at: Record<string, string>;
  body: unknown;
  request: unknown[];
}

/** Where the calls are made, and by whom. */
const CREDENTIALS = { url: "http://127.0.0.1:1", token: "fo_laptop_made-up" };

/** Returns a call of each endpoint of a document, with every parameter that it lists, each of which has its own name there as its value. */
function stated({ paths, components }: Requests): Stated[] {
  const endpoints = Object.entries(paths).flatMap(([path, methods]) =>
    Object.entries(methods).map(([method, endpoint]) => ({ path, method, endpoint })),
  );
  return endpoints.map(({ path, method, endpoint }) => {
    const keys = endpoint.parameters.map(({ $ref }) =>
      $ref.slice("#/components/parameters/".length),
    );
    const sent = (place: string): [string, string][] =>
      keys
        .filter((key) => components.parameters[key]?.in === place)
        .map((key) => [components.parameters[key]?.name ?? "", key]);
    const parts = new Map(sent("path"));
    const filled = path.replaceAll(
      /\{([^{}]+)\}/gu,
      (whole, name: string) => parts.get(name) ?? whole,
    );
    const query = new URLSearchParams(sent("query")).toString();
    const headers = new Map([["authorization", `Bearer ${CREDENTIALS.token}`], ...sent("header")]);
    const body = endpoint.requestBody === undefined ? undefined : { of: endpoint.operationId };
    if (body !== undefined) {
      headers.set("content-type", "application/json");
    }
    return {
      name: endpoint.operationId,
      at: Object.fromEntries(keys.map((key) => [camel(key), key])),
      body,
      request: [
        method.toUpperCase(),
        `${CREDENTIALS.url}${filled}${query === "" ? "" : "?"}${query}`,
        Object.fromEntries(headers),
        body === undefined ? "" : JSON.stringify(body),
      ],
    };
  });
}

/** Makes a call by the function of the committed modules that has its endpoint's name, or fails where none has. */
async function make({ name, at, body }: Stated): Promise<void> {
  const [collection = "", act = ""] = name.split(".");
  const module: unknown = await import(`../src/api/${collection}.ts`);
  const call = new Map<string, unknown>(Object.entries(module ?? {})).get(camel(act));
  if (typeof call !== "function") {
    throw new TypeError(`no call is named \`${name}\``);
  }
  await Reflect.apply(call, undefined, [CREDENTIALS, at, body]);
}

/**
 * Each call sends what the document says of its endpoint, and nothing else.
 *
 * Scenario: each endpoint of `contracts/api.json` is called by its function in the committed modules, with a value of its own for each parameter that the document lists, the ones that may be left out among them, and a body where it takes one; a stand-in for `fetch` keeps each request and answers an envelope.
 *
 * Expected behavior:
 * - each request has the endpoint's method, and its path with each part filled;
 * - its query holds each parameter that the document puts there, under its name there, and no other;
 * - its headers are those that the document lists, the token's, and the body's type where it has one; and its body is the one given;
 * - there are endpoints.
 */
test("each call sends what its endpoint's document says, and nothing else", async () => {
  const api = await readFile(new URL("contracts/api.json", ROOT), "utf8");
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the tests of `crates/wire` hold the document to this shape
  const calls = stated(JSON.parse(api) as Requests);
  const heard: unknown[] = [];
  vi.stubGlobal("fetch", async (request: Request) => {
    const { method, url, headers } = request;
    heard.push([method, url, Object.fromEntries(headers), await request.text()]);
    return Response.json({ command: "card", ok: true, result: {} });
  });
  onTestFinished(() => {
    vi.unstubAllGlobals();
  });

  for (const call of calls) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the requests are kept in the document's order
    await make(call);
  }

  expect(heard).toEqual(calls.map(({ request }) => request));
  expect(heard.length).toBeGreaterThan(0);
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
 * What the document says in a form that the generator does not read fails, and is never left out of a call.
 *
 * Scenario: the calls are written of an endpoint with, in turn, a parameter of its own that no component holds, one that the document does not define, a body that is no JSON, an answer whose shape is written in place, no name, no word on what it asks, a scheme that the generator does not know, two schemes at once, and a permission asked of a pool's token, and of an attempt's.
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
  ["not say what `POST /deals/{deal}` asks of its", { security: [{ token: [], pool: [] }] }],
  ["what `POST /deals/{deal}` asks of its caller", { security: [{ pool: ["deal.hand-back"] }] }],
  ["`POST /deals/{deal}` asks of its caller", { security: [{ attempt: ["deal.hand-back"] }] }],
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
