// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at d1a5293, by The kinegraph Authors; adapted (ORIGIN.md).
// The app as a person meets it: served by the built program, and opened in the pinned browser.
//
// `FIRSTORDER` is the path of a program that was built with the bundle. The test runs its `up` in a
// folder of its own, which starts a Postgres, so CI alone runs this, in the job `program`, once the
// build of Postgres stands in the machine's cache folder: nothing is fetched here. `up` says where its
// person signs in to a terminal alone, and a job has none, so `script` of util-linux, which Ubuntu has,
// runs it at one, and a person signs in by that address in the browser.
import { type Browser, open, type Page, started } from "firstorder-ui-tools/browser";
import { afterAll, beforeAll, expect, test } from "vitest";

import { ADDRESSES } from "../src/shell/addresses.ts";
import { OLDEST } from "../src/shell/server/again.ts";
import { STILL } from "../src/shell/holding.tsx";
import { planted } from "./program/planted.ts";
import { type Running, runs } from "./program/running.ts";

const ROOT = new URL("../../../", import.meta.url);

/** The content policy that the program sends with each page and file. */
const POLICY =
  "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

/** What a browser keeps of a sign-in, with which another context of it is signed in too. */
type SignIn = Awaited<ReturnType<Awaited<ReturnType<Browser["newContext"]>>["storageState"]>>;

let running: Running;
let origin = "";
let browser: Browser;
let signIn: SignIn;

/** Signs in at the address that the program said, as its person does, and returns what the browser keeps of it. */
async function signsIn(address: string): Promise<SignIn> {
  const context = await browser.newContext({ serviceWorkers: "block" });
  const page = await open(context, address);
  await page.getByRole("button", { name: "Join" }).click();
  await page.waitForURL(`${origin}/`);
  const kept = await context.storageState();
  await context.close();
  return kept;
}

beforeAll(async () => {
  browser = await started(ROOT);
  running = runs(process.env["FIRSTORDER"]);
  const said = await running.says();
  ({ origin } = said);
  signIn = await signsIn(said.opens);
}, 120_000);

afterAll(async () => {
  await browser?.close();
  await running?.ends();
}, 60_000);

/**
 * Tells `wrong` each thing that goes wrong in `context`, and keeps in `answered` the headers of each page and
 * file that is answered: what an endpoint answers has headers of its own. A page that looks for something new
 * leaves the feed at the first line about a card. Where a reader leaves an answer before it has closed, the browser
 * says that its request failed, though it was answered, so a request is told only where no answer came.
 */
function watched(
  context: Awaited<ReturnType<Browser["newContext"]>>,
  wrong: string[],
  answered: Map<string, Record<string, string>>,
): void {
  context.on("weberror", (thrown) => {
    wrong.push(thrown.error().message);
  });
  context.on("console", (said) => {
    if (said.type() === "error") {
      wrong.push(said.text());
    }
  });
  const came = new Set<object>();
  context.on("requestfailed", (request) => {
    if (!came.has(request)) {
      wrong.push(`${request.url()} was not answered`);
    }
  });
  context.on("response", (response) => {
    came.add(response.request());
    const asked = new URL(response.url());
    if (asked.origin !== origin || response.status() !== 200) {
      wrong.push(`${asked.href} answered ${response.status()}`);
    }
    if (!asked.pathname.startsWith("/v1/")) {
      answered.set(asked.pathname, response.headers());
    }
  });
}

/** Returns the ending of a path, or nothing for the address of a page. */
function kind(path: string): string {
  return /\.[a-z]+$/u.exec(path)?.[0] ?? "";
}

/** Returns, of an answer's headers, those that say how long it is kept and what a browser may do with it. */
function held(headers: Record<string, string>): (string | undefined)[] {
  return ["cache-control", "content-security-policy", "x-content-type-options"].map(
    (header) => headers[header],
  );
}

/** Returns the same headers as the program owes them at a path: a file under `/assets/` is named by its digest. */
function owed(path: string): string[] {
  const kept = path.startsWith("/assets/") ? "public, max-age=31536000, immutable" : "no-cache";
  return [kept, POLICY, "nosniff"];
}

/** Returns the row of the ask that says this. */
function row(page: Page, says: string): ReturnType<Page["locator"]> {
  return page.locator(".k-item").filter({ hasText: says });
}

/** How long a test waits for an open page to show what was written: ten seconds, and the calls of a reading. */
const SHOWN = { timeout: 20_000 };

/** How long a test waits for an open page to say where a piece stands, which changes with no line of the log: as old as what a page shows may be, and the calls of a reading. */
const STOOD = { timeout: OLDEST + SHOWN.timeout };

/**
 * Whoever signs in sees what waits for them in their organisation, and the page keeps to it while it is open.
 *
 * Scenario: the person who signed in opens the app on an organisation that has no piece. Meanwhile their laptop
 * makes one, and puts two asks on it: for the yes to its brief, and a question, which it then answers. The person
 * accepts the brief on the page.
 *
 * Expected behavior:
 * - the page says at first that nothing is at work yet;
 * - both asks come to it, and the question goes from it once it is answered, with no press of the reader's;
 * - the accept takes the other away, and the page says that nothing needs the reader;
 * - all of it is in the document that was opened, and nothing goes wrong in it.
 */
test("whoever signs in sees what waits for them, and it goes as it is answered", async () => {
  const wrong: string[] = [];
  const context = await browser.newContext({ serviceWorkers: "block", storageState: signIn });
  watched(context, wrong, new Map());
  const page = await open(context, `${origin}/`);
  await page.getByText("Nothing is at work yet.").waitFor();
  await page.evaluate(() => {
    document.body.dataset["kept"] = "yes";
  });
  const [brief, question] = [row(page, "Is the brief right?"), row(page, "Where does it go?")];
  const laptop = running.laptop();
  const piece = await laptop.makes("Export the log");
  await laptop.asks(piece, "acceptance", "Is the brief right?");
  const ask = await laptop.asks(piece, "question", "Where does it go?");
  await brief.waitFor(SHOWN);
  await question.waitFor(SHOWN);
  await laptop.answers(piece, ask);
  await question.waitFor({ state: "detached", ...SHOWN });
  // a press is taken once the rows have stood still, and this page has the clock of the machine
  await page.waitForTimeout(2 * STILL);
  await brief.getByRole("button", { name: "Accept" }).click();
  await brief.waitFor({ state: "detached", ...SHOWN });
  await page.getByText("Nothing needs you.").waitFor();
  const kept = await page.evaluate(() => document.body.dataset["kept"]);
  // read before the close, which ends what the page is asking
  const found = [...wrong];
  await context.close();

  expect(kept).toBe("yes");
  expect(found).toEqual([]);
}, 90_000);

/**
 * The program serves the app at each of its addresses, and a page asks nothing but the program.
 *
 * Scenario: the program's `up` serves in a folder of its own, and a laptop makes a piece there; the browser of
 * the person who signed in opens an address of each page of the table, the one of a piece at that piece. A page
 * that is not built yet draws nothing, so an element that names a theme, as every page's own does, is put in each
 * document. The packages' notices are asked for beside them.
 *
 * Expected behavior:
 * - each address answers 200, throws nothing and says no error, as a refusal by the content policy is;
 * - every request is the program's to answer, and is answered 200;
 * - the design system's sheet is in force, and each of its faces is loaded;
 * - the index, the script, the sheet, the fonts and the notices each carry the content policy, say that
 *   their type is not to be guessed, and are kept for a year under `/assets/` and asked for again
 *   anywhere else.
 */
test("the program serves the app at every address, with its headers", async () => {
  const wrong: string[] = [];
  const answered = new Map<string, Record<string, string>>();
  const context = await browser.newContext({ serviceWorkers: "block", storageState: signIn });
  watched(context, wrong, answered);

  const laptop = running.laptop();
  const key = await laptop.keyOf(await laptop.makes("Open every page"));
  const paths = ADDRESSES.map(([pattern]) =>
    pattern.replace(":piece", key).replace(/:\w+/u, "one"),
  );
  const drawn: { ground: string; faces: string[] }[] = [];
  for (const path of paths) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one address at a time, so that what is wrong is told in its order
    const page = await open(context, `${origin}${path}`);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    const look = await page.evaluate(() => {
      const themed = document.createElement("div");
      themed.dataset["theme"] = "light";
      document.body.append(themed);
      return {
        ground: getComputedStyle(themed).backgroundColor,
        faces: [...document.fonts].map((face) => face.status),
      };
    });
    drawn.push(look);
  }
  // read before the close, which ends what a page is asking
  const found = [...wrong];
  await context.close();
  const notices = await fetch(`${origin}/licenses.md`);
  answered.set("/licenses.md", Object.fromEntries(notices.headers));

  expect(found).toEqual([]);
  expect(notices.status).toBe(200);
  expect(drawn).toHaveLength(ADDRESSES.length);
  for (const { ground, faces } of drawn) {
    expect(ground).not.toBe("rgba(0, 0, 0, 0)");
    expect(new Set(faces)).toEqual(new Set(["loaded"]));
  }
  expect([...answered.keys()].map((path) => kind(path))).toEqual(
    expect.arrayContaining(["", ".js", ".css", ".ttf", ".md"]),
  );
  expect(Object.fromEntries([...answered].map(([path, headers]) => [path, held(headers)]))).toEqual(
    Object.fromEntries([...answered.keys()].map((path) => [path, owed(path)])),
  );
});

/**
 * The content policy is in force in the browser: a page runs and loads nothing that is not a file of
 * the program's.
 *
 * Scenario: a style and a script written into the page, and a picture of another host's, are put in the
 * document of the app's first page, as an agent's text would put them if it were drawn as markup.
 *
 * Expected behavior:
 * - the browser refuses each of the three, by the part of the policy that names its kind;
 * - the script did not run.
 */
test("a page runs no script, takes no style and loads no picture but the program's", async () => {
  const context = await browser.newContext({ serviceWorkers: "block", storageState: signIn });
  const page = await open(context, `${origin}/`);

  const { refused, title } = await planted(page);
  await context.close();

  expect(refused).toEqual(["img-src", "script-src-elem", "style-src-elem"]);
  expect(title).toBe("firstorder");
});

/**
 * Whoever is not signed in is brought to the sign-in.
 *
 * Scenario: a browser that holds no cookie of the program's opens its first address.
 *
 * Expected behavior:
 * - the browser is at the sign-in, which asks for the organisation, since nobody said one.
 */
test("whoever is not signed in is brought to the sign-in", async () => {
  const context = await browser.newContext({ serviceWorkers: "block" });
  const page = await context.newPage();
  await page.goto(`${origin}/`);
  await page.waitForURL(`${origin}/sign-in`);
  const field = page.getByRole("textbox", { name: "Name" });
  await field.waitFor();
  const fields = await field.count();
  await context.close();

  expect(fields).toBe(1);
});

/**
 * A piece opens from Overview, and its page keeps to it while it stands open.
 *
 * Scenario: a laptop makes a piece, and puts a question on it. The person who signed in opens Overview, and there
 * the piece, by its key in the question's row. The program has no place where agents run, so no agent looks at the
 * piece, and that is what it waits for; and nobody has said yes to it. Meanwhile the agent on the laptop writes a
 * comment on it, and then pauses it for its person.
 *
 * Expected behavior:
 * - the page has the piece's title, what it asks for and its question, and comes to say where it stands in the
 *   sentence that the program said of it last;
 * - the comment, and that the piece is paused and by whom, come to it with no press of the reader's;
 * - it has the acts that the piece takes as it then stands, and the one answer of the question; no Accept, since
 *   nobody is asked for that and the question comes first; and no More, since it still waits for its yes, and so ends
 *   by a no and by no Close;
 * - all of it is in the document that was opened, and nothing goes wrong in it.
 */
test("a piece opens from Overview, and its page follows what happens to it", async () => {
  const wrong: string[] = [];
  const context = await browser.newContext({ serviceWorkers: "block", storageState: signIn });
  watched(context, wrong, new Map());
  const laptop = running.laptop();
  const piece = await laptop.makes("Count the exports", "Say how many were made this week.");
  await laptop.asks(piece, "question", "Which week is it?");
  const key = await laptop.keyOf(piece);

  const page = await open(context, `${origin}/`);
  await row(page, "Which week is it?").getByRole("link", { name: key }).click();
  await page.waitForURL(`${origin}/pieces/${key}`);
  await page.getByRole("heading", { name: "Count the exports" }).waitFor();
  await page.evaluate(() => {
    document.body.dataset["kept"] = "yes";
  });
  await page.getByText("Say how many were made this week.").waitFor();
  await row(page, "Which week is it?").waitFor();
  await expect
    .poll(async () => {
      const says = await laptop.standing(piece);
      const words = await page.locator("main").innerText();
      return words.includes(says);
    }, STOOD)
    .toBe(true);

  await laptop.comments(piece, "The week begins on a Monday.");
  await page.getByText("The week begins on a Monday.").waitFor(SHOWN);
  await laptop.pauses(piece);
  await page.getByText("Paused by you").waitFor(SHOWN);
  const presses = await page.locator("main").getByRole("button").allTextContents();
  const kept = await page.evaluate(() => document.body.dataset["kept"]);
  // read before the close, which ends what the page is asking
  const found = [...wrong];
  await context.close();

  expect(presses).toEqual(["Resume", "Take over", "Here", "Send"]);
  expect(kept).toBe("yes");
  expect(found).toEqual([]);
}, 150_000);

/**
 * A piece that waits for its yes is accepted from its page by whoever is signed in, and then says so.
 *
 * Scenario: a laptop makes a piece, and asks for the yes to its brief. The person who signed in opens its page, and
 * accepts. The program has no place where agents run, so what it says of the piece may be the same once it has the
 * yes, and the piece goes no further than to wait for its start.
 *
 * Expected behavior:
 * - the program has the yes: the piece comes to wait for its start, which a yes alone does;
 * - the ask goes, with no press of the reader's after that, and no Accept is left on the page;
 * - the page comes to say where the piece stands in the sentence that the program said of it last;
 * - nothing goes wrong in the page.
 */
test("a piece that waits for its yes is accepted from its page, and then says so", async () => {
  const wrong: string[] = [];
  const context = await browser.newContext({ serviceWorkers: "block", storageState: signIn });
  watched(context, wrong, new Map());
  const laptop = running.laptop();
  const piece = await laptop.makes("Sort the stamps", "Say which are left.");
  await laptop.asks(piece, "acceptance", "Is this brief right?");
  const page = await open(context, `${origin}/pieces/${await laptop.keyOf(piece)}`);
  const ask = row(page, "Is this brief right?");
  await ask.waitFor();
  await page.waitForTimeout(2 * STILL);
  await ask.getByRole("button", { name: "Accept", exact: true }).click();
  await expect.poll(() => laptop.role(piece), SHOWN).toBe("waiting_to_start");
  await ask.waitFor({ state: "detached", ...SHOWN });
  const accept = page.getByRole("button", { name: "Accept", exact: true });
  await expect.poll(() => accept.count(), SHOWN).toBe(0);
  await expect
    .poll(async () => {
      const says = await laptop.standing(piece);
      const words = await page.locator("main").innerText();
      return words.includes(says);
    }, STOOD)
    .toBe(true);
  // read before the close, which ends what the page is asking
  const found = [...wrong];
  await context.close();

  expect(found).toEqual([]);
}, 150_000);

/** How long a test may take that waits for several acts to be shown, each by a reading. */
const LONG = { timeout: 150_000 };

/** Takes an act in the head of a piece's page: by its button at a desk, and on a phone, whose head has none, in the menu that More opens. It waits first, since a press is not taken just after the acts moved. */
async function takes(page: Page, width: number, act: string): Promise<void> {
  await page.waitForTimeout(2 * STILL);
  if (width === 390) {
    await page.getByRole("button", { name: "More", exact: true }).click();
    await page.getByRole("menuitem", { name: act, exact: true }).click();
  } else {
    await page.getByRole("button", { name: act, exact: true }).click();
  }
}

/**
 * Whoever is signed in steers a piece from its page.
 *
 * Scenario: a laptop makes a piece, and the person who signed in opens its page at a desk, and on a phone. They pause
 * it, and let it go on; take it over, and hand it back; and write a comment.
 *
 * Expected behavior:
 * - the page says that the piece is paused by its reader, and taken over by them, as each is so, and no more once
 *   it is not;
 * - the program says one thing of the piece while it is paused, and another once it goes on;
 * - the box is empty once the comment stands on the page;
 * - all of it is in the document that was opened, and nothing goes wrong in it.
 */
test.for([
  ["at a desk", 1440],
  ["on a phone", 390],
] as const)(
  "whoever is signed in steers a piece from its page, %s",
  LONG,
  async ([where, width]) => {
    const wrong: string[] = [];
    const context = await browser.newContext({
      serviceWorkers: "block",
      storageState: signIn,
      viewport: { width, height: 900 },
    });
    watched(context, wrong, new Map());
    const laptop = running.laptop();
    const piece = await laptop.makes(`Weigh the parcels ${where}`);
    const key = await laptop.keyOf(piece);
    const page = await open(context, `${origin}/pieces/${key}`);
    await page.getByRole("heading", { name: `Weigh the parcels ${where}` }).waitFor();
    await page.evaluate(() => {
      document.body.dataset["kept"] = "yes";
    });

    const paused = page.getByText("Paused by you");
    await takes(page, width, "Pause");
    await paused.waitFor(SHOWN);
    const meanwhile = await laptop.standing(piece);
    await takes(page, width, "Resume");
    await paused.waitFor({ state: "detached", ...SHOWN });
    const after = await laptop.standing(piece);

    const taken = page.getByText("Taken over by you");
    await takes(page, width, "Take over");
    await taken.waitFor(SHOWN);
    await takes(page, width, "Hand back");
    await taken.waitFor({ state: "detached", ...SHOWN });

    const box = page.getByRole("textbox", { name: `Comment on ${key}` });
    await box.fill("Mind the heavy ones.");
    await page.waitForTimeout(2 * STILL);
    await page.getByRole("button", { name: "Send", exact: true }).click();
    await expect.poll(() => box.inputValue(), SHOWN).toBe("");
    const words = await page.getByText("Mind the heavy ones.").count();
    const kept = await page.evaluate(() => document.body.dataset["kept"]);
    // read before the close, which ends what the page is asking
    const found = [...wrong];
    await context.close();

    expect(after).not.toBe(meanwhile);
    expect(words).toBe(1);
    expect(kept).toBe("yes");
    expect(found).toEqual([]);
  },
);

/**
 * A piece that is not there is told so in the program's words.
 *
 * Scenario: the person who signed in opens the page of a key that no piece has.
 *
 * Expected behavior:
 * - the page has the program's own refusal, and does not say that the program is out of reach.
 */
test("a piece that is not there is said so in the program's words", async () => {
  const context = await browser.newContext({ serviceWorkers: "block", storageState: signIn });
  const laptop = running.laptop();
  const made = await laptop.keyOf(await laptop.makes("Open no other page"));
  const key = made.replace(/\d+$/u, "999999");
  const says = await laptop.refusal(key);

  const page = await open(context, `${origin}/pieces/${key}`);
  const alert = page.getByRole("alert");
  await alert.waitFor();
  const words = await alert.innerText();
  const away = await page.getByText("Offline").count();
  await context.close();

  expect(words).toContain(says);
  expect(away).toBe(0);
});
