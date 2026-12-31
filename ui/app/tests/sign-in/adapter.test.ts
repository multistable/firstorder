// SPDX-License-Identifier: Apache-2.0
// The adapter of sign-in: what the page's address says of how a person came, where each act has the
// browser go or what it sends, and where an invitation's code goes and does not.
import { readFileSync } from "node:fs";

import { afterEach, expect, test, vi } from "vitest";

import { signInOf } from "../../src/pages/sign-in/adapter/adapter.ts";
import { ORGANISATION_ID } from "../../src/pages/sign-in/adapter/came.ts";
import type { Choosing, SignInPort } from "../../src/pages/sign-in/port.ts";
import type { Done } from "../../src/shell/port.ts";
import { inTurn } from "../helpers/card.ts";
import { wordsOf } from "../helpers/markup.ts";
import { serve } from "../helpers/serve.ts";
import { grounded, type Opened, opened, ORIGIN } from "../helpers/sign-in.tsx";

/** An invitation's code, made up: 43 characters, as the program draws one. */
const CODE = "Zm9yLWEtdGVzdC1hbG9uZS1hbmQtb2Ytbm8td29ydGg";
/** The link that a person was invited by. */
const LINK = `/sign-in?org=quillmoor#${CODE}`;
/** Where the made-up issuer signs people in. */
const ISSUER = "https://issuer.invalid/authorize?state=one";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** The page stands otherwise than a test opened it for. */
class Otherwise extends Error {}

/** Returns the port of a page that was opened for one way to stand. */
function standing<Kind extends SignInPort["kind"]>(
  { port }: Opened,
  kind: Kind,
): Extract<SignInPort, { readonly kind: Kind }> {
  if (port.kind !== kind) {
    throw new Otherwise(port.kind);
  }
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- its kind was just read
  return port as Extract<SignInPort, { readonly kind: Kind }>;
}

/** Takes Cancel of a page that offers it. */
function cancelled({ cancel }: Choosing): Done {
  if (cancel === undefined) {
    throw new Otherwise("no Cancel");
  }
  return cancel();
}

/** Stands for a press that is lacking, and does nothing. */
function done(): Done {
  return Promise.resolve("done");
}

/** Returns a server's answer that says where the browser goes next. */
function begun(): object {
  return { ok: true, command: "login", result: { address: ISSUER }, next_actions: [] };
}

/**
 * An invitation's code is taken out of the address before anything else is done, and is drawn nowhere.
 *
 * Scenario: the link of an invitation is opened, whose code stands after `#`, and the page that comes of it
 * is drawn at both widths, before and after its act is refused.
 *
 * Expected behavior:
 * - the first thing that the page does is to take the place of its address by one without the code, and it
 *   does nothing else and asks for nothing;
 * - the browser's address holds the organisation and no code;
 * - neither the words of the page, at either width, nor what its port holds, nor its refusal has the code.
 */
test("an invitation's code is out of the address first, and is drawn nowhere", async () => {
  const asked = serve(() => "nothing");
  const page = opened(LINK);
  const [did, before] = [[...page.did], asked.length];
  const port = standing(page, "first-sign-in");
  const refusal = await port.join();
  const drawn = (["desk", "phone"] as const).map((width) =>
    wordsOf(grounded(port, { width, theme: "light" })),
  );

  expect([did, before]).toEqual([["stands at /sign-in?org=quillmoor"], 0]);
  expect(page.address()).toBe(`${ORIGIN}/sign-in?org=quillmoor`);
  expect(drawn).toEqual(["Join quillmoor Join", "Join quillmoor Join"]);
  expect(JSON.stringify([port, refusal])).not.toContain(CODE);
});

/**
 * Join shows the code to the server in the body of one call, and the browser goes where the server says.
 *
 * Scenario: the link of an invitation is opened, and Join is taken, which the server answers with the
 * address at the issuer.
 *
 * Expected behavior:
 * - one call is made, to an address that holds neither the organisation nor the code, whose body holds the
 *   two and nothing else;
 * - the browser then goes to the address that the server gave, and the act is done.
 */
test("Join sends the code in the body of its call, and goes where the server says", async () => {
  const asked = serve(begun);
  const page = opened(LINK);

  await expect(standing(page, "first-sign-in").join()).resolves.toBe("done");

  expect(asked).toEqual([
    { to: "POST /v1/login", body: { organisation: "quillmoor", code: CODE }, key: null },
  ]);
  expect(page.did.slice(1)).toEqual([`goes to ${ISSUER}`]);
});

/**
 * A press that the server refuses, or that nothing answers, ends as the refusal, and the page stays.
 *
 * Scenario: Join is taken three times: the server refuses the first, nothing answers the second, and the
 * third is answered.
 *
 * Expected behavior:
 * - the first ends as the server wrote its refusal, and the second in the TypeScript client's words;
 * - the browser goes nowhere by either;
 * - the third is sent the same code again, and has the browser go on.
 */
test("a press that is refused, or gets no answer, leaves the page as it is", async () => {
  const away = {
    ok: false,
    command: "login",
    error: {
      code: "away",
      class: "transient",
      message: "The issuer that people sign in at cannot be asked now, so nothing began.",
      retryable: true,
    },
    fix: "Ask to sign in again later; while it stays so, whoever runs the program finds in its log which case it is.",
    next_actions: [],
  };
  const asked = serve(inTurn(away, "nothing", begun()));
  const page = opened(LINK);
  const { join } = standing(page, "first-sign-in");
  const ends: Awaited<Done>[] = [await join(), await join()];
  const went = page.did.slice(1);
  ends.push(await join());

  expect(ends).toEqual([
    {
      message: away.error.message,
      code: "away",
      class: "transient",
      retryable: true,
      fix: away.fix,
    },
    { message: "Nothing answered the call." },
    "done",
  ]);
  expect(went).toEqual([]);
  expect(asked.map(({ body }) => body)).toEqual(
    [1, 2, 3].map(() => ({ organisation: "quillmoor", code: CODE })),
  );
  expect(page.did.slice(1)).toEqual([`goes to ${ISSUER}`]);
});

/**
 * What the address says of an organisation is how the page stands, and a text that is no id is passed over.
 *
 * Scenario: the page is opened at eight addresses: with an organisation; with none; with the one that the
 * person came from to choose another; with a sentence, a capital, one letter and 40 of them in an
 * organisation's place; and with a code and no organisation.
 *
 * Expected behavior:
 * - with an organisation it offers to sign in to it, and leads to the page at which another is chosen;
 * - with none, and with a text that is no organisation's id, it asks which one, and says no word of it;
 * - Cancel is offered to the person who came from an organisation alone;
 * - the code that nothing can be done with is taken out of the address all the same.
 */
test("the page stands by what its address says", () => {
  const texts = ["You are locked out", "Quillmoor", "q", "q".repeat(40)];
  const open = opened("/sign-in?org=quillmoor");
  const others = [
    "/sign-in",
    "/sign-in?from=quillmoor",
    ...texts.map((text) => `/sign-in?org=${encodeURIComponent(text)}&from=Quillmoor`),
  ].map((address) => opened(address).port);
  const lost = opened(`/sign-in#${CODE}`);

  expect(open.port).toEqual({
    kind: "signed-out",
    organisation: "quillmoor",
    signIn: expect.any(Function) as unknown,
    another: "/sign-in?from=quillmoor",
  });
  expect(others.map((port) => [port.kind, "cancel" in port])).toEqual([
    ["choosing", false],
    ["choosing", true],
    ...texts.map(() => ["choosing", false]),
  ]);
  expect([lost.port.kind, lost.address()]).toEqual(["choosing", `${ORIGIN}/sign-in`]);
});

/**
 * Each act that calls nothing has the browser go to one address, and to the server's own to sign in.
 *
 * Scenario: Sign in is taken; then, on the page that "Another organisation" leads to, Continue with the
 * organisation's id, with that id in capitals between spaces, as a title of the page draws it, and with a
 * text that is no id; and Cancel.
 *
 * Expected behavior:
 * - Sign in and Continue go to where the server has people sign in, with the organisation in the query, in
 *   small letters, and escaped where it is no id;
 * - Cancel goes back to the page of the organisation that the person came from;
 * - no call is made, and each act is done.
 */
test("an act that calls nothing has the browser go to one address", async () => {
  const asked = serve(() => "nothing");
  const first = opened("/sign-in?org=quillmoor");
  const signedOut = standing(first, "signed-out");
  const ends = [await signedOut.signIn()];
  const second = opened(signedOut.another);
  const choosing = standing(second, "choosing");
  for (const act of [
    () => choosing.goOn("northgate"),
    () => choosing.goOn(" NORTHGATE "),
    () => choosing.goOn("a & b"),
    () => cancelled(choosing),
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one act at a time, as a hand takes them
    ends.push(await act());
  }

  expect(first.did).toEqual(["goes to /v1/login?org=quillmoor"]);
  expect(second.did).toEqual([
    "goes to /v1/login?org=northgate",
    "goes to /v1/login?org=northgate",
    "goes to /v1/login?org=a+%26+b",
    "goes to /sign-in?org=quillmoor",
  ]);
  expect(ends).toEqual(["done", "done", "done", "done", "done"]);
  expect(asked).toEqual([]);
});

/**
 * Whoever the server sends back refused reads why, by the code that the address gives.
 *
 * Scenario: the page is opened as the server sends a browser to it: with each of its four codes and with
 * one that the page does not know, each with an organisation; and with a code alone, as where what was
 * given was no organisation's id.
 *
 * Expected behavior:
 * - each says its own sentence, and the code that is not known says what a fault of the program's says;
 * - the way back leads to the organisation that was tried, and to no organisation where none is known.
 */
test("a refusal is read from the address by its code", () => {
  const pages = ["not_signed_in", "away", "busy", "bug", "teapot"].map((code) =>
    opened(`/sign-in?org=quillmoor&refused=${code}`),
  );
  const alone = opened("/sign-in?refused=not_signed_in");

  const says = pages.map((page) => wordsOf(grounded(page.port)).replace(" Back to sign-in", ""));

  expect(says).toEqual([
    "You were not signed in to quillmoor. Start again, from your invitation's link if you have one. If it goes on, ask an admin of quillmoor.",
    "You were not signed in, because the service that checks who you are does not answer as it should. Try again later. If it goes on, tell whoever runs this program.",
    "You were not signed in, because the database did not answer. Try again in a minute.",
    "You were not signed in, because of a fault in the program. Try again. If it goes on, tell whoever runs it.",
    "You were not signed in, because of a fault in the program. Try again. If it goes on, tell whoever runs it.",
  ]);
  expect(pages.map((page) => standing(page, "refused").back)).toEqual(
    pages.map(() => "/sign-in?org=quillmoor"),
  );
  expect(standing(alone, "refused").back).toBe("/sign-in");
});

/**
 * An invitation's link that is opened where the page stands already is read as at first.
 *
 * Scenario: the page stands for an organisation, and what stands after `#` changes to a code, for which a
 * browser opens nothing.
 *
 * Expected behavior:
 * - the page opens itself anew, once, and did nothing before.
 */
test("a link that changes the code alone opens the page anew", () => {
  const page = opened("/sign-in?org=quillmoor");
  const before = [...page.did];
  page.follows(`#${CODE}`);

  expect([before, page.did]).toEqual([[], ["opens anew"]]);
});

/**
 * What the server does not answer yet is drawn once it is given.
 *
 * Scenario: the adapter is given what it lacks, made up: who invited a person who comes by an invitation,
 * and a command line's asking on the page of an organisation.
 *
 * Expected behavior:
 * - the first page says who invited, and as what;
 * - the second is the one by which the command line asks, with its code and its own press.
 */
test("what is lacking is drawn once it is given", () => {
  const invited = { by: "Mira Okafor", as: "an engineer" };
  const commandLine = { code: "7K2M-9QXD", signIn: done };
  const organisation = "quillmoor";
  const ports = (
    [
      { kind: "invited", organisation, code: CODE },
      { kind: "signed-out", organisation },
    ] as const
  ).map((came) => signInOf({ url: ORIGIN }, came, { invited, commandLine }));

  expect(ports).toEqual([
    {
      kind: "first-sign-in",
      organisation,
      invited,
      join: expect.any(Function) as unknown,
    },
    { kind: "command-line", organisation, code: "7K2M-9QXD", signIn: done },
  ]);
});

/**
 * The page and the program say alike which text is an organisation's id.
 *
 * Scenario: the form by which the page reads an id is set beside the one that the program publishes.
 *
 * Expected behavior:
 * - the two are one text.
 */
test("an organisation's id has the form that the program publishes", () => {
  const contract = new URL("../../../../contracts/organisation-id.json", import.meta.url);
  const published: unknown = JSON.parse(readFileSync(contract, "utf8"));

  expect(published).toMatchObject({ pattern: ORGANISATION_ID.source });
});
