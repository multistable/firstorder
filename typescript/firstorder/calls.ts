// SPDX-License-Identifier: Apache-2.0
// Writes the calls of the TypeScript client from the document of the endpoints,
// `contracts/api.json`: a module for each collection, with a function for each of its endpoints,
// and `parameters.ts`, with a type for each parameter that the endpoints share. The commands of a
// collection stand in a module of their own, `cards-commands.ts` beside `cards.ts`, and those past
// what one module holds in the next, `cards-commands-2.ts`; the collection's module passes them on,
// so that it gives each call of its collection.
//
// A function takes the credentials, the endpoint's parameters as the fields of one object where it
// lists any, and the body where it takes one, each of the type that its contract's module declares; it
// answers the type of a result or that of a refusal, or, where the endpoint answers lines, gives
// them one by one. `src/send.ts` carries it. An endpoint whose `security` is an empty list takes
// no token, since a forge alone calls it: it has no function. What else the document
// says in a form that is not read here fails, and is never left out of a call in silence.
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";

import { format, resolveConfig } from "prettier";

import { isSchema } from "./parts.ts";
import { lowered, named, type Place, resolved } from "./references.ts";

/** The document's name among the contracts. */
export const DOCUMENT = "api.json";

/** The module of the parameters. */
const PARAMETERS = "parameters.ts";

/** The contract that states what each command is made with. */
const COMMANDS = "commands.json";

/** How many commands one module holds at most: as many as fit in the lines that a file of code may have. */
const HELD = 30;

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

/** The document, and what a module written from it imports: each contract's module, by the namespace that it goes by, the functions that carry its calls, and the types of the parameters that its calls take. */
interface Read {
  place: Place;
  document: unknown;
  imports: Map<string, string>;
  carriers: Set<Carrier>;
  taken: Set<string>;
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

/** The media type of a body, and of an answer, that is one object of JSON. */
const JSON_MEDIA = "application/json";

/** The media type of an answer that is lines, each one object of JSON. */
const LINES_MEDIA = "application/x-ndjson";

/** Returns the schema of what a body or an answer of an endpoint is, in the media type given. */
function content(node: unknown, media: string): unknown {
  return within(node, "content", media, "schema");
}

/** Whether a credential of each security scheme may hold a permission: a pool's token and an attempt's hold none, and the endpoint's own sentence says who alone calls it. */
const SCHEMES: Record<string, boolean> = {
  laptop: true,
  automation: true,
  "sign-in": true,
  pool: false,
  attempt: false,
};

/** Returns what a function's comment says of the permissions that its endpoint asks, in the order in which they are asked; nothing where it asks none. */
function asking(permissions: string[]): string {
  const each = permissions.map((one) => `\`${one}\``);
  const last = each.pop();
  if (last === undefined) {
    return "";
  }
  return each.length === 0
    ? ` It asks the permission ${last}.`
    : ` It asks the permissions ${each.join(", ")} and ${last}, in this order.`;
}

/** Returns what an endpoint does, and the permissions that it asks where it asks any, as its function's comment says them; or fails where what opens it is not said by choices of one scheme each that is read here, every one of which asks the same. */
function said(operation: unknown, what: string): string {
  const says = text(within(operation, "description"), `the sentence of ${what}`);
  const security = within(operation, "security");
  const choices = Array.isArray(security) ? security.map((choice) => entries(choice)) : [];
  const asked = choices.map(([[scheme, permissions] = ["", undefined], ...others]) => {
    const read = others.length === 0 && Array.isArray(permissions);
    const holds = Object.hasOwn(SCHEMES, scheme) ? SCHEMES[scheme] : undefined;
    return read && (holds === true || (holds === false && permissions.length === 0))
      ? asking(permissions.map(String))
      : undefined;
  });
  const [asks] = asked;
  if (asks === undefined || asked.some((one) => one !== asks)) {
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
  const sent = Object.values(FIELDS).flatMap((field) => {
    const held = takes.filter((one) => one.sent === field);
    const each = held.map((one) => `${JSON.stringify(one.name)}: at.${one.field}`);
    // A call says what fills its path though nothing does.
    const left = held.length === 0 && field !== FIELDS["path"];
    return left ? [] : [`${field}: { ${each.join(", ")} }`];
  });
  const given =
    body === undefined
      ? []
      : [`body: ${await typed(read, content(body, JSON_MEDIA), `the body of ${what}`)}`];
  const call = [
    `method: ${JSON.stringify(method)}`,
    `path: ${JSON.stringify(path)}`,
    ...sent,
    ...(body === undefined ? [] : ["body"]),
  ];
  for (const { type } of takes) {
    read.taken.add(type);
  }
  const fields = takes.map(({ type }) => `parameters.${type}`).join(" & ");
  const at = takes.length === 0 ? [] : [`at: ${fields}`];
  return `/** ${said(operation, what)} */
export function ${lowered(act)}(${["credentials: Credentials", ...at, ...given].join(", ")}): Promise<${types.join(" | ")}> {
  return ${carrier}(credentials, { ${call.join(", ")} });
}`;
}

/** Returns whether an endpoint takes a token of its caller: all do but one whose `security` is an empty list, which the document publishes so where a forge alone calls it and signs what it sends, by a secret that no caller of this client holds. */
function takesToken(operation: unknown): boolean {
  const security = within(operation, "security");
  return !Array.isArray(security) || security.length > 0;
}

/** An endpoint of a collection: its act there, and its path, its method and what the document says of it. */
type Endpoint = [string, [string, string, unknown]];

/** Returns whether an endpoint takes a command, which its body says: the contract of the commands states it. */
function isCommand([, [, , operation]]: Endpoint): boolean {
  const reference = within(content(within(operation, "requestBody"), JSON_MEDIA), "$ref");
  return typeof reference === "string" && reference.split("#")[0] === COMMANDS;
}

/** Returns the parts of the module that holds the functions of the endpoints given: what it imports, which `own`, which nothing was written into yet, gathers, and each function, in the document's order. */
async function functions(
  own: Read,
  endpoints: Endpoint[],
  shared: Map<string, Parameter>,
): Promise<string[]> {
  const all: string[] = [];
  for (const [act, endpoint] of endpoints) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the functions are in the document's order
    all.push(await written(own, endpoint, act, shared));
  }
  const heads = [
    imported(own),
    `import { type Credentials, ${[...own.carriers].toSorted().join(", ")} } from "../send.ts";`,
    ...(own.taken.size === 0 ? [] : [`import type * as parameters from "./${PARAMETERS}";`]),
  ];
  return [heads.join("\n"), ...all];
}

/** Returns the endpoints of the document that take a token, by their collection, each with its act there, as its name says them: `cards.edit`. */
function grouped(document: unknown): Map<string, Endpoint[]> {
  const all = new Map<string, Endpoint[]>();
  for (const [path, methods] of entries(within(document, "paths"))) {
    for (const [method, operation] of entries(methods).filter(([, one]) => takesToken(one))) {
      const name = text(
        within(operation, "operationId"),
        `the name of \`${method.toUpperCase()} ${path}\``,
      );
      const [collection = "", ...act] = name.split(".");
      const one: Endpoint = [act.join("."), [path, method.toUpperCase(), operation]];
      all.set(collection, [...(all.get(collection) ?? []), one]);
    }
  }
  return all;
}

/** Returns the modules that hold the commands of a collection, each by its name with the endpoints that it holds: in the document's order, and no more in one than a module may hold. */
function beside(collection: string, commands: Endpoint[]): [string, Endpoint[]][] {
  return Array.from({ length: Math.ceil(commands.length / HELD) }, (_none, at) => [
    `${collection}-commands${at === 0 ? "" : `-${at + 1}`}.ts`,
    commands.slice(at * HELD, (at + 1) * HELD),
  ]);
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

  const module = (): Read => ({
    place,
    document,
    imports: new Map(),
    carriers: new Set(),
    taken: new Set(),
  });
  const read = module();
  const shared = await parameters(read);
  await keep(PARAMETERS, [imported(read), ...[...shared.values()].map((one) => one.declared)]);
  for (const [collection, endpoints] of grouped(document)) {
    const commands = endpoints.filter((one) => isCommand(one));
    const others = endpoints.filter((one) => !isCommand(one));
    const parts: string[] = [];
    if (others.length > 0) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the modules are in the document's order
      parts.push(...(await functions(module(), others, shared)));
    }
    const passed: string[] = [];
    for (const [name, held] of beside(collection, commands)) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the modules are in the document's order
      await keep(name, await functions(module(), held, shared));
      passed.push(`export * from "./${name}";`);
    }
    if (passed.length > 0) {
      parts.push(`/** Each command of the collection. */\n${passed.join("\n")}`);
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the modules are in the document's order
    await keep(`${collection}.ts`, parts);
  }
  return modules;
}
