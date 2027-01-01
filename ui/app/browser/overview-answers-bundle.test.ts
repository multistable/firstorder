// SPDX-License-Identifier: Apache-2.0
// What an answer to an ask of Overview does, as the built app draws it in the pinned browser: when its row goes,
// where the focus is then, what the next press is taken for, and what is left of it for another reader.
// `pnpm --dir ui run screens` runs it.
import { type Browser, open, ORIGIN, type Page, started } from "firstorder-ui-tools/browser";
import { afterAll, beforeAll, expect, test } from "vitest";

import { STILL } from "../src/shell/holding.tsx";
import { CALLER } from "../tests/helpers/card.ts";
import { askedCard, waiting } from "../tests/helpers/work.ts";
import {
  ACCEPTANCE,
  commands,
  DAY,
  isKept,
  marks,
  opened,
  ORG,
  PATIENCE,
  QUESTION,
  refusal,
  row,
  type Server,
  SIGN_OFF,
} from "./opened.ts";

let browser: Browser;

beforeAll(async () => {
  browser = await started(new URL("../../../", import.meta.url));
});

afterAll(async () => {
  await browser?.close();
});

/** Returns what the server says to a command that wrote the line of this number. */
function wrote(line: number): object {
  const result = { card: "c-2", revision: 43, seqs: [line] };
  return { ok: true, command: "accept", result, next_actions: [] };
}

/** Returns the words of the ask whose words have the focus, or nothing where no ask's have it. */
async function focusedAsk(page: Page): Promise<string> {
  const words = await page.evaluate(() => {
    const at = document.activeElement;
    return at?.className === "k-item-body" ? at.textContent : "";
  });
  return words;
}

/**
 * An accept takes its row away once the page was read again at what it wrote, with no reload.
 *
 * Scenario: three asks wait, the first for the yes to a brief. The reader accepts it by the keyboard. The server
 * writes the line 41, and the first reading after it still gives the log at 40, with the ask; the next gives it at
 * 41, without.
 *
 * Expected behavior:
 * - one command is sent, with the revision of the brief;
 * - while the log is read at 40 the row stands, and says that the accept is sending;
 * - at 41 the row is gone, the two others stand, and the words of the next ask have the focus;
 * - the document is the one that was opened.
 */
test("an accept takes its row away once the page shows what it wrote", async () => {
  const { page, server, asked, wrong, passes, shut } = await opened(browser, DAY);
  await row(page, "QUI-2").waitFor();
  await marks(page);
  await passes(STILL);
  asked();
  const sent: unknown[] = [];
  server.instead = commands(wrote(41), sent);
  await page.getByRole("button", { name: "Accept" }).press("Enter");
  await expect
    .poll(async () => {
      await passes(1);
      return asked();
    }, PATIENCE)
    .toContain(`${ORG}/asks`);
  const meanwhile = await row(page, "QUI-2").getByRole("status").innerText();
  server.work = { ...DAY, asks: [QUESTION, SIGN_OFF], place: 41 };
  await expect
    .poll(async () => {
      await passes(250);
      return page.locator(".k-item").count();
    }, PATIENCE)
    .toBe(2);
  await expect.poll(() => focusedAsk(page), PATIENCE).toContain("QUI-5");
  const kept = await isKept(page);
  await shut();

  expect(sent).toEqual([["POST /v1/orgs/quillmoor/cards/c-2/accept", { brief_revision: 3 }]]);
  expect(meanwhile).toBe("accept\u00A0· sending");
  expect(kept).toBe(true);
  expect(wrong).toEqual([]);
});

/**
 * A refusal stands in its ask while the page is read again by itself, and goes with the ask.
 *
 * Scenario: the reader signs off a change that moved on since the page was read, which is refused. Somebody puts
 * another ask, so that the page is read again; and then somebody settles the one that was refused.
 *
 * Expected behavior:
 * - the refusal stands in the row, in the server's words, and stands there still once the page has the new ask;
 * - it is gone once its ask is.
 */
test("a refusal stands while the page is read again, until its ask is gone", async () => {
  const { page, server, wrong, passes, shut } = await opened(browser, DAY);
  await row(page, "QUI-9").waitFor();
  await passes(STILL);
  server.instead = commands(refusal("stale", "conflict", "The card moved on."));
  await page.getByRole("button", { name: "Sign off" }).click();
  const alert = row(page, "QUI-9").getByRole("alert");
  await alert.waitFor();
  const more = waiting(12, "signoff", { card: askedCard(12) });
  server.work = { ...DAY, asks: [ACCEPTANCE, QUESTION, SIGN_OFF, more], place: 41 };
  await passes(10_000);
  await page.getByRole("button", { name: "and 1 more" }).waitFor();
  const still = await alert.innerText();
  server.work = { ...DAY, asks: [ACCEPTANCE, QUESTION, more], place: 42 };
  await passes(10_000);
  await row(page, "QUI-9").waitFor({ state: "detached" });
  const alerts = await page.getByRole("alert").count();
  await shut();

  expect(still).toContain("The card moved on.");
  expect(alerts).toBe(0);
  expect(wrong).toEqual([]);
});

/** Has the server answer each command at once, by a line of its own, and from then on hold no ask of that command's card. Returns where the commands went. */
function answersAtOnce(server: Server): string[] {
  const sent: string[] = [];
  const answer = (to: string): object => {
    sent.push(to);
    const line = 40 + sent.length;
    const asks = (server.work.asks ?? []).filter(
      ({ ask }) => !to.includes(`/${ask?.card.id ?? ""}/`),
    );
    server.work = { ...server.work, asks, place: line };
    return wrote(line);
  };
  server.instead = ({ to }) => (to.startsWith("POST") ? answer(to) : undefined);
  return sent;
}

/** Returns the middle of a button of an ask's row, where a pointer presses it. */
async function middle(page: Page, key: string, name: string): Promise<{ x: number; y: number }> {
  const box = await row(page, key).getByRole("button", { name }).boundingBox();
  return { x: (box?.x ?? 0) + (box?.width ?? 0) / 2, y: (box?.y ?? 0) + (box?.height ?? 0) / 2 };
}

/**
 * The second of two clicks on one point does not answer the ask that came to stand there.
 *
 * Scenario: two asks for the yes to a brief stand one above the other, and the server answers each call at once. The
 * reader clicks Accept of the first. It goes, and the second stands in its place, with its Accept where that of the
 * first was. They click that point again at once; and once more after half a second.
 *
 * Expected behavior:
 * - the second click sends nothing, and the row stands, with its press;
 * - the third accepts the second ask.
 */
test("the second of two clicks on one point does not answer the next ask", async () => {
  const next = waiting(5, "acceptance", { question: "Is the brief right?" });
  const { page, server, wrong, passes, settles, shut } = await opened(browser, {
    ...DAY,
    asks: [ACCEPTANCE, next],
  });
  await row(page, "QUI-5").waitFor();
  await passes(STILL);
  const sent = answersAtOnce(server);
  const point = await middle(page, "QUI-2", "Accept");
  await page.mouse.click(point.x, point.y);
  await settles(row(page, "QUI-2"), 0);
  const under = await middle(page, "QUI-5", "Accept");
  await page.mouse.click(point.x, point.y);
  const presses = await row(page, "QUI-5").getByRole("button").allTextContents();
  const second = [...sent];
  await passes(STILL);
  await page.mouse.click(point.x, point.y);
  await settles(page.getByText("Nothing needs you."), 1);
  await shut();

  expect(under).toEqual(point);
  expect({ second, presses }).toEqual({
    second: ["POST /v1/orgs/quillmoor/cards/c-2/accept"],
    presses: ["Accept"],
  });
  expect(sent.slice(1)).toEqual(["POST /v1/orgs/quillmoor/cards/c-5/accept"]);
  expect(wrong).toEqual([]);
});

/**
 * Each answer gives the focus to the ask that follows it, also to one that an answer before gave it to.
 *
 * Scenario: four asks wait, of which three are drawn. The reader signs off by the keyboard the first, then the last
 * that is drawn by now, and then that which came to stand there, each once the one before it is gone.
 *
 * Expected behavior:
 * - after each the words of an ask have the focus: of the second, of the fourth, and of the second again.
 */
test("each answer gives the focus to the ask that follows it", async () => {
  const asks = [2, 5, 9, 12].map((number) => waiting(number, "signoff"));
  const { page, server, wrong, passes, settles, shut } = await opened(browser, { ...DAY, asks });
  await row(page, "QUI-9").waitFor();
  answersAtOnce(server);
  const stood: string[] = [];
  for (const key of ["QUI-2", "QUI-9", "QUI-12"]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each answer follows the one before it
    await passes(STILL);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await row(page, key).getByRole("button", { name: "Sign off" }).press("Enter");
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await settles(row(page, key), 0);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    stood.push(await focusedAsk(page));
  }
  await shut();

  expect(stood.map((words) => /QUI-\d+/u.exec(words)?.[0])).toEqual(["QUI-5", "QUI-12", "QUI-5"]);
  expect(wrong).toEqual([]);
});

/** Has the server refuse each sign-off, and answer each accept by a line that the log is not read at as long as a test runs. Returns the keys of the accepts. */
function keepsWaiting(server: Server): (string | null)[] {
  const keys: (string | null)[] = [];
  server.instead = ({ to, key }) => {
    if (to.endsWith("/accept")) {
      keys.push(key);
      return wrote(900);
    }
    return to.includes("/check") ? refusal("stale", "conflict", "It moved on.") : undefined;
  };
  return keys;
}

/** Ben Ode, who reads in the same organisation. */
const BEN = { ...CALLER, actor: "a-ben", name: "Ben Ode", address: "ben@quillmoor.example" };

/**
 * A page is one person's: as another signs in in the same browser it begins anew, with nothing of the last reader's.
 *
 * Scenario: an accept of the reader's wrote a line that the log is not read at yet, so that it is said to be
 * sending, and a sign-off of theirs was refused. Ben signs in in another window, and opens the app there. Nothing is
 * written. He presses Accept in the first window.
 *
 * Expected behavior:
 * - the first page is Ben's with no wait for its next asking, and has no mark, no refusal and no focus;
 * - his press is taken, under a key of its own.
 */
test("a page begins anew for another reader, with nothing of the last one's", async () => {
  const { page, server, wrong, passes, settles, shut } = await opened(browser, DAY);
  await row(page, "QUI-2").waitFor();
  await passes(STILL);
  const keys = keepsWaiting(server);
  await row(page, "QUI-9").getByRole("button", { name: "Sign off" }).press("Enter");
  await row(page, "QUI-9").getByRole("alert").waitFor();
  await passes(STILL);
  await row(page, "QUI-2").getByRole("button", { name: "Accept" }).press("Enter");
  await row(page, "QUI-2").getByRole("status").waitFor();
  server.work = { ...DAY, caller: BEN };
  const other = await open(page.context(), `${ORIGIN}/`);
  await settles(row(other, "QUI-2"), 1);
  await settles(page.getByText("BO", { exact: true }), 1);
  await settles(row(page, "QUI-2"), 1);
  const stands = {
    marks: await page.locator("main").getByRole("status").count(),
    refusals: await page.getByRole("alert").count(),
    focus: await page.evaluate(() => document.activeElement?.tagName),
  };
  await passes(STILL);
  await row(page, "QUI-2").getByRole("button", { name: "Accept" }).press("Enter");
  await expect.poll(() => keys.length, PATIENCE).toBe(2);
  await shut();

  expect(stands).toEqual({ marks: 0, refusals: 0, focus: "BODY" });
  expect(new Set(keys).size).toBe(2);
  expect(wrong).toEqual([]);
});
