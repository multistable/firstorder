// SPDX-License-Identifier: Apache-2.0
// Makes calls through the TypeScript client, for the tests of the built program, which start it with
// `node`: the address and the token are in `FIRSTORDER_URL` and `FIRSTORDER_TOKEN`, and standard
// input is a list of calls in JSON, each with its endpoint's collection and act, what it is made at,
// and its body where it has one. It makes them in order, and prints the list of their answers on one
// line, an answer that is lines as the list of them.
import { json } from "node:stream/consumers";

/** One call, as a test asks for it. */
interface Asked {
  collection: string;
  act: string;
  at: unknown;
  body?: unknown;
}

/** Returns the calls that a test wrote on standard input. */
async function read(): Promise<Asked[]> {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the test that started this wrote it
  return (await json(process.stdin)) as Asked[];
}

const credentials = {
  url: process.env["FIRSTORDER_URL"],
  token: process.env["FIRSTORDER_TOKEN"],
};

/** Returns whether an answer is lines, which are given one by one. */
function isLines(answer: unknown): answer is AsyncIterable<unknown> {
  return typeof answer === "object" && answer !== null && Symbol.asyncIterator in answer;
}

/** Makes a call by the function that its collection's module has for its act: `hand-back` is `handBack`. */
async function answered({ collection, act, at, body }: Asked): Promise<unknown> {
  const calls: unknown = await import(`../src/api/${collection}.ts`);
  const name = act.replaceAll(/-(.)/gu, (_whole, first: string) => first.toUpperCase());
  const call = new Map<string, unknown>(Object.entries(calls ?? {})).get(name);
  if (typeof call !== "function") {
    throw new TypeError(`the TypeScript client has no \`${collection}.${name}\``);
  }
  const answer: unknown = await Reflect.apply(call, undefined, [credentials, at, body]);
  if (!isLines(answer)) {
    return answer;
  }
  const lines: unknown[] = [];
  for await (const line of answer) {
    lines.push(line);
  }
  return lines;
}

const answers: unknown[] = [];
for (const asked of await read()) {
  // oxlint-disable-next-line eslint/no-await-in-loop -- a call may need what the one before it wrote
  answers.push(await answered(asked));
}
// oxlint-disable-next-line eslint/no-console -- this is a program, and the line is what it says
console.log(JSON.stringify(answers));
