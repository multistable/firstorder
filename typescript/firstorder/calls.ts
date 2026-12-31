// SPDX-License-Identifier: Apache-2.0
// Writes the calls of the TypeScript client from the document of the endpoints,
// `contracts/api.json`: a module for each collection, with a function for each of its endpoints,
// and `parameters.ts`, with a type for each parameter that the endpoints share.
//
// A function takes the credentials, the endpoint's parameters as the fields of one object, and the
// body where the endpoint takes one, each of the type that its contract's module declares; it
// answers the type of a result or that of a refusal, or, where the endpoint answers lines, gives
// them one by one. `src/send.ts` carries it. Where more than one call of a module takes the same
// parameters, one function of the module says where they go, and each of them names it. What the
// document says in a form that is not read here fails, and is never left out of a call in silence.
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";

import { format, resolveConfig } from "prettier";

import { isSchema } from "./parts.ts";
import { lowered, named, type Place, resolved } from "./references.ts";

/** The document's name among the contracts. */
export const DOCUMENT = "api.json";

/** The module of the parameters. */
const PARAMETERS = "parameters.ts";

/** How a reference to a shared parameter opens. */
const SHARED = "#/components/parameters/";

/** The field of a call that holds the parameters of each place that the document names. */
const FIELDS: Record<string, string> = { path: "parts", header: "headers", query: "query" };

/** A parameter that endpoints share: the name of its field, and of its type; the field of a call that sends it, and the name that it goes by there; and the declaration of its type. */
interface Parameter {
  field: string;
  type: string;
  sent: string;
  name: string;
  declared: string;
}

/** The function of `src/send.ts` that carries a call: `lines` where its endpoint answers lines, and `send` elsewhere. */
type Carrier = "lines" | "send";

/** The document, and what a module written from it imports: each contract's module, by the namespace that it goes by, and the functions that carry its calls; and the parameters that more than one of its calls takes, each list of them as its type. */
interface Read {
  place: Place;
  document: unknown;
  imports: Map<string, string>;
  carriers: Set<Carrier>;
  again: Set<string>;
}

/** Returns what stands in a value of the document under each of the keys in turn, or nothing. */
function within(node: unknown, ...keys: string[]): unknown {
  let found = node;
  for (const key of keys) {
    found = isSchema(found) && Object.hasOwn(found, key) ? found[key] : undefined;
  }
  return found;
}

/** Returns the entries of an object of the document, or none where it is no object. */
function entries(node: unknown): [string, unknown][] {
  return isSchema(node) ? Object.entries(node) : [];
}

/** Returns the text that a value of the document is, or fails, saying what is no text. */
function text(node: unknown, what: string): string {
  if (typeof node !== "string") {
    throw new TypeError(`\`${DOCUMENT}\` gives ${what} in no form that a call is written from`);
  }
  return node;
}

/** Returns the type that a schema of the document states, and imports it where it is a reference into another contract. */
async function typed(read: Read, schema: unknown, what: string): Promise<string> {
  const type = within(schema, "type");
  if (type === "string") {
    return "string";
  }
  if (type === "integer") {
    return "number";
  }
  const reference = text(within(schema, "$ref"), `the shape of ${what}`);
  const one = await resolved(read.place, `${read.place.schemas}${DOCUMENT}`, reference);
  read.imports.set(one.space, one.module);
  return `${one.space}.${one.name}`;
}

/** Returns the lines that import what a module's types name. */
function imported({ imports }: Read): string {
  const lines = [...imports].map(
    ([space, module]) => `import type * as ${space} from "../contracts/${module.slice(2)}";`,
  );
  return lines.toSorted().join("\n");
}

/** Returns each parameter that the endpoints share, by its name among the document's components. */
async function parameters(read: Read): Promise<Map<string, Parameter>> {
  const all = new Map<string, Parameter>();
  for (const [key, one] of entries(within(read.document, "components", "parameters"))) {
    const what = `the parameter \`${key}\``;
    const [field, type] = [lowered(key), named(key)];
    const sent = text(
      FIELDS[text(within(one, "in"), `the place of ${what}`)],
      `the place of ${what}`,
    );
    const name = text(within(one, "name"), `the name of ${what}`);
    const says = text(within(one, "description"), `the sentence of ${what}`);
    // oxlint-disable-next-line eslint/no-await-in-loop -- the imports are kept in the document's order
    const value = await typed(read, within(one, "schema"), what);
    const optional = within(one, "required") === true ? "" : "?";
    const declared = `/** ${says} */\nexport interface ${type} { ${field}${optional}: ${value}; }`;
    all.set(key, { field, type, sent, name, declared });
  }
  return all;
}

/** Returns the parameters that an endpoint lists, each a reference to a shared one, or fails. */
function listed(operation: unknown, what: string, shared: Map<string, Parameter>): Parameter[] {
  const list = within(operation, "parameters");
  const all: unknown[] = Array.isArray(list) ? list : [];
  return all.map((one) => {
    const reference = text(within(one, "$ref"), `a parameter of ${what}`);
    const found = shared.get(reference.slice(SHARED.length));
    if (!reference.startsWith(SHARED) || found === undefined) {
      throw new Error(
        `\`${DOCUMENT}\` gives ${what} the parameter \`${reference}\`, which it does not define`,
      );
    }
    return found;
  });
}

/** Returns the type of an object that holds the parameters given. */
function held(takes: Parameter[]): string {
  return takes.map(({ type }) => `parameters.${type}`).join(" & ");
}

/** Returns the fields by which a call sends the parameters given, each where the document says. */
function filled(takes: Parameter[]): string[] {
  return Object.values(FIELDS).flatMap((field) => {
    const there = takes.filter((one) => one.sent === field);
    const each = there.map((one) => `${JSON.stringify(one.name)}: at.${one.field}`);
    return there.length === 0 ? [] : [`${field}: { ${each.join(", ")} }`];
  });
}

/** Returns the name of the function that says where the calls go that take the parameters given: `atOrgCard` for those of an organisation and a card. It is made of these alone, so that no other endpoint changes it. */
function going(takes: Parameter[]): string {
  return `at${takes.map(({ type }) => type).join("")}`;
}

/** Returns the function that says where the calls go that take the parameters given. */
function goes(takes: Parameter[]): string {
  return `/** Returns where the calls go that take these parameters, and what they send there beside a body. */
function ${going(takes)}(at: ${held(takes)}): Pick<Call, "headers" | "parts" | "query"> {
  return { ${filled(takes).join(", ")} };
}`;
}

/** The media type of a body, and of an answer, that is one object of JSON. */
const JSON_MEDIA = "application/json";

/** The media type of an answer that is lines, each one object of JSON. */
const LINES_MEDIA = "application/x-ndjson";

/** Returns the schema of what a body or an answer of an endpoint is, in the media type given. */
function content(node: unknown, media: string): unknown {
  return within(node, "content", media, "schema");
}

/** What an endpoint's function says of the permissions that its security scheme lists, by the scheme: a laptop's token or an automation's is asked one at most, and a pool's token and an attempt's none, since the endpoint's own sentence says that the pool's runner, or the attempt's turn host, calls it. */
const SCHEMES: Record<string, (permissions: unknown[]) => string | undefined> = {
  token: (permissions) =>
    permissions.map((one) => ` It asks the permission \`${String(one)}\`.`).join(""),
  pool: (permissions) => (permissions.length === 0 ? "" : undefined),
  attempt: (permissions) => (permissions.length === 0 ? "" : undefined),
};

/** Returns what an endpoint does, and the permission that it asks where it asks one, as its function's comment says them; or fails where it names no one scheme that is read here. */
function said(operation: unknown, what: string): string {
  const says = text(within(operation, "description"), `the sentence of ${what}`);
  const security = within(operation, "security");
  const schemes = Array.isArray(security) && security.length === 1 ? entries(security[0]) : [];
  const [[scheme, permissions] = ["", undefined], ...others] = schemes;
  const asks =
    others.length === 0 && Array.isArray(permissions) && Object.hasOwn(SCHEMES, scheme)
      ? SCHEMES[scheme]?.(permissions)
      : undefined;
  if (asks === undefined) {
    throw new TypeError(`\`${DOCUMENT}\` does not say what ${what} asks of its caller`);
  }
  return `${says}${asks}`;
}

/** Returns the function of an endpoint, named for its act. */
async function written(
  read: Read,
  [path, method, operation]: [string, string, unknown],
  act: string,
  shared: Map<string, Parameter>,
): Promise<string> {
  const what = `\`${method} ${path}\``;
  const takes = listed(operation, what, shared);
  const body = within(operation, "requestBody");
  const answers = entries(within(operation, "responses"));
  const types: string[] = [];
  let carrier: Carrier = "send";
  for (const [status, answer] of answers) {
    const lines = content(answer, LINES_MEDIA);
    const schema = lines ?? content(answer, JSON_MEDIA);
    // oxlint-disable-next-line eslint/no-await-in-loop -- the union is in the document's order
    const type = await typed(read, schema, `the answer \`${status}\` of ${what}`);
    if (lines === undefined) {
      types.push(type);
    } else {
      carrier = "lines";
      types.push(`AsyncGenerator<${type}, void>`);
    }
  }
  read.carriers.add(carrier);
  const given =
    body === undefined
      ? []
      : [`body: ${await typed(read, content(body, JSON_MEDIA), `the body of ${what}`)}`];
  const at = JSON.stringify(path);
  const [before, places] = read.again.has(held(takes))
    ? [`const path = ${at};\n  `, ["path", `...${going(takes)}(at)`]]
    : ["", [`path: ${at}`, ...filled(takes)]];
  const call = [
    `method: ${JSON.stringify(method)}`,
    ...places,
    ...(body === undefined ? [] : ["body"]),
  ];
  return `/** ${said(operation, what)} */
export function ${lowered(act)}(${["credentials: Credentials", `at: ${held(takes)}`, ...given].join(", ")}): Promise<${types.join(" | ")}> {
  ${before}return ${carrier}(credentials, { ${call.join(", ")} });
}`;
}

/** Returns, of the parameters that each endpoint of a module lists, those that more than one lists, each once, in the endpoints' order. */
function repeated(all: Parameter[][]): Parameter[][] {
  const types = all.map((takes) => held(takes));
  return all.filter((_takes, n) => {
    const type = types[n] ?? "";
    return types.indexOf(type) === n && types.lastIndexOf(type) !== n;
  });
}

/** Returns the endpoints of the document by their collection, each with its act there, as its name says them: `cards.edit`. */
function grouped(document: unknown): Map<string, [string, [string, string, unknown]][]> {
  const all = new Map<string, [string, [string, string, unknown]][]>();
  for (const [path, methods] of entries(within(document, "paths"))) {
    for (const [method, operation] of entries(methods)) {
      const name = text(
        within(operation, "operationId"),
        `the name of \`${method.toUpperCase()} ${path}\``,
      );
      const [collection = "", ...act] = name.split(".");
      const one: [string, [string, string, unknown]] = [
        act.join("."),
        [path, method.toUpperCase(), operation],
      ];
      all.set(collection, [...(all.get(collection) ?? []), one]);
    }
  }
  return all;
}

/** Returns each module of the calls, by its path, laid out as every file of the package is; or none where the contracts hold no document of the endpoints. */
export async function calls(place: Place): Promise<Map<string, string>> {
  const at = new URL(`${place.schemas}${DOCUMENT}`, place.root);
  const modules = new Map<string, string>();
  if (!existsSync(at)) {
    return modules;
  }
  const document: unknown = JSON.parse(await readFile(at, "utf8"));
  const settings = await resolveConfig(import.meta.filename);
  const keep = async (name: string, parts: string[]): Promise<void> => {
    const laid = await format(parts.join("\n\n"), { ...settings, parser: "typescript" });
    modules.set(`${place.calls}${name}`, laid);
  };

  const opened = (again: Parameter[][]): Read => ({
    place,
    document,
    imports: new Map(),
    carriers: new Set(),
    again: new Set(again.map((takes) => held(takes))),
  });
  const read = opened([]);
  const shared = await parameters(read);
  await keep(PARAMETERS, [imported(read), ...[...shared.values()].map((one) => one.declared)]);
  for (const [collection, endpoints] of grouped(document)) {
    const again = repeated(
      endpoints.map(([, [path, method, operation]]) =>
        listed(operation, `\`${method} ${path}\``, shared),
      ),
    );
    const own = opened(again);
    const functions = again.map((takes) => goes(takes));
    for (const [act, endpoint] of endpoints) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the functions are in the document's order
      functions.push(await written(own, endpoint, act, shared));
    }
    const carried = [
      ...(again.length === 0 ? [] : ["type Call"]),
      "type Credentials",
      ...[...own.carriers].toSorted(),
    ];
    const heads = [
      imported(own),
      `import { ${carried.join(", ")} } from "../send.ts";`,
      `import type * as parameters from "./${PARAMETERS}";`,
    ];
    // oxlint-disable-next-line eslint/no-await-in-loop -- the modules are in the document's order
    await keep(`${collection}.ts`, [heads.join("\n"), ...functions]);
  }
  return modules;
}
