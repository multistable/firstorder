// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at d1a5293, by The kinegraph Authors; adapted (ORIGIN.md).
// The app as a person meets it: served by the built program, and opened in the pinned browser.
//
// `FIRSTORDER` is the path of a program that was built with the bundle. The test runs its `up` in a
// folder of its own, which starts a Postgres, so CI alone runs this, in the job `program`, once the
// build of Postgres stands in the machine's cache folder: nothing is fetched here.
import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";

import { type Browser, open, type Page, started } from "firstorder-ui-tools/browser";
import { afterAll, beforeAll, expect, test } from "vitest";

import { ADDRESSES } from "../src/shell/addresses.ts";

const ROOT = new URL("../../../", import.meta.url);

/** The content policy that the program sends with each page and file. */
const POLICY =
  "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

let folder = "";
let server: ChildProcess;
let origin = "";
let browser: Browser;

beforeAll(async () => {
  const program = process.env["FIRSTORDER"];
  if (program === undefined) {
    throw new Error("give the path of the built program in the variable FIRSTORDER");
  }
  folder = mkdtempSync(join(tmpdir(), "firstorder-"));
  const [home, repository, programs] = ["home", "repository", "programs"].map((name) =>
    join(folder, name),
  );
  for (const made of [home, join(repository ?? "", ".git"), programs]) {
    mkdirSync(made ?? "", { recursive: true });
  }
  const nowhere = "http://127.0.0.1:1";
  const child = spawn(program, ["up"], {
    cwd: repository,
    env: {
      HOME: home,
      USER: "ada",
      PATH: programs,
      XDG_CACHE_HOME: process.env["XDG_CACHE_HOME"] ?? join(homedir(), ".cache"),
      HTTPS_PROXY: nowhere,
      ALL_PROXY: nowhere,
    },
    stdio: ["ignore", "pipe", "inherit"],
  });
  server = child;
  const lines = createInterface(child.stdout);
  const said: unknown[] = await Promise.race([once(lines, "line"), once(lines, "close")]);
  origin = `http://${address(said[0])}`;
  browser = await started(ROOT);
}, 120_000);

afterAll(async () => {
  await browser?.close();
  if (server !== undefined && server.exitCode === null) {
    const ended = once(server, "exit");
    server.kill("SIGTERM");
    await ended;
  }
  rmSync(folder, { recursive: true, force: true });
}, 60_000);

/** Returns the address that the program says that it listens on, in its first line. */
function address(line: unknown): string {
  const said: unknown = typeof line === "string" ? JSON.parse(line) : undefined;
  if (typeof said === "object" && said !== null && "address" in said) {
    return String(said.address);
  }
  throw new Error(`the program's first line gives no address: ${String(line)}`);
}

/** Tells `wrong` each thing that goes wrong in `context`, and keeps in `answered` the headers of each path that is answered. */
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
  context.on("requestfailed", (request) => {
    wrong.push(`${request.url()} was not answered`);
  });
  context.on("response", (response) => {
    const asked = new URL(response.url());
    if (asked.origin !== origin || response.status() !== 200) {
      wrong.push(`${asked.href} answered ${response.status()}`);
    }
    answered.set(asked.pathname, response.headers());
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

/** Puts a style, a script and another host's picture in a page, and returns what of the policy refused each, once three are refused, with the page's title, which the script would change. */
async function planted(page: Page): Promise<{ refused: string[]; title: string }> {
  const found = await page.evaluate(async () => {
    const told: string[] = [];
    const every = new Promise<void>((resolve) => {
      document.addEventListener("securitypolicyviolation", ({ effectiveDirective }) => {
        told.push(effectiveDirective);
        if (told.length === 3) {
          resolve();
        }
      });
    });
    const style = document.createElement("style");
    style.textContent = "body { display: none }";
    const script = document.createElement("script");
    script.textContent = "document.title = 'ran'";
    const picture = document.createElement("img");
    picture.src = "https://firstorder.invalid/picture.png";
    document.body.append(style, script, picture);
    await every;
    return { refused: told.toSorted(), title: document.title };
  });
  return found;
}

/**
 * The program serves the app at each of its addresses, and a page asks nothing but the program.
 *
 * Scenario: the program's `up` serves in a folder of its own; the browser opens an address of each page
 * of the table, with no token. A page that is not built yet draws nothing, so an element that names a
 * theme, as every page's own does, is put in each document. The packages' notices are asked for beside them.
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
  const context = await browser.newContext({ serviceWorkers: "block" });
  watched(context, wrong, answered);

  const paths = ADDRESSES.map(([pattern]) => pattern.replace(/:\w+/u, "one"));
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
  await context.close();
  const notices = await fetch(`${origin}/licenses.md`);
  answered.set("/licenses.md", Object.fromEntries(notices.headers));

  expect(wrong).toEqual([]);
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
  const context = await browser.newContext({ serviceWorkers: "block" });
  const page = await open(context, `${origin}/`);

  const { refused, title } = await planted(page);
  await context.close();

  expect(refused).toEqual(["img-src", "script-src-elem", "style-src-elem"]);
  expect(title).toBe("firstorder");
});
