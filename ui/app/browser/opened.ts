// SPDX-License-Identifier: Apache-2.0
// A page of the built app at its address in the pinned browser, for whoever is signed in: how a test opens it, and
// of Overview the day that its server holds. Nothing listens: the browser's driver answers each request from here,
// and the page's clock is the test's.
import { type Browser, open, ORIGIN, type Page } from "firstorder-ui-tools/browser";
import { expect } from "vitest";

import type { Answers, Asked } from "../tests/helpers/card.ts";
import { listed, waiting, type Work, working } from "../tests/helpers/work.ts";
import { served } from "./served.ts";

/** When each page is opened, by its own clock. */
const START = new Date("2026-12-10T14:20:00Z");
/** Where the server answers of the reader's organisation. */
export const ORG = "GET /v1/orgs/quillmoor";
/** The one call by which an open page asks whether anything moved. */
export const PLACE = `${ORG}/asks?limit=1`;
/** How long a test waits for what the browser does by itself. */
export const PATIENCE = { timeout: 10_000 };

/** What the server holds, and what it answers a call with in place of what it holds: both as the test last wrote them. */
export interface Server {
  work: Work;
  instead: (asked: Asked) => ReturnType<Answers> | undefined;
}

/** A page of the app as it was opened: the browser's page, its server, what it asked since this was last read, and what went wrong. */
export interface Opened {
  readonly page: Page;
  readonly server: Server;
  readonly asked: () => string[];
  readonly wrong: readonly string[];
  /** Lets time pass in the page. */
  readonly passes: (milliseconds: number) => Promise<void>;
  /** Waits until as many of these are drawn, while a moment passes in the page again and again: what it asks by itself waits for its clock. */
  readonly settles: (found: ReturnType<Page["locator"]>, count: number) => Promise<void>;
  readonly shut: () => Promise<void>;
}

/** Answers no call in place of what the server holds. */
export function held(): undefined {
  // every call is answered by what the server holds
}

/** Where a page is opened: its address, which is Overview's where none is given, and how wide its window is, a desk's where that is not given. */
interface Where {
  readonly at?: string;
  readonly width?: number;
}

/** Opens the built app, after another page of it, for a reader whose server holds this, and has it ask for the first time. Its clock stands still, but as the test moves it. */
export async function opened(
  browser: Browser,
  work: Work,
  instead: Server["instead"] = held,
  { at = "/", width = 1440 }: Where = {},
): Promise<Opened> {
  const server: Server = { work, instead };
  const answers: Answers = (one) => server.instead(one) ?? working(server.work)(one);
  const viewport = { width, height: 900 };
  const { context, asked, wrong } = await served(browser, answers, { viewport });
  await context.clock.install({ time: new Date(START.getTime() - 1000) });
  await context.clock.pauseAt(START);
  const page = await open(context, `${ORIGIN}/projects`);
  await page.goto(`${ORIGIN}${at}`);
  const passes = async (milliseconds: number): Promise<void> => {
    await page.clock.runFor(milliseconds);
  };
  await expect
    .poll(async () => {
      await passes(1);
      return asked.length;
    }, PATIENCE)
    .toBeGreaterThan(0);
  return {
    page,
    server,
    asked: () => asked.splice(0).map(({ to }) => to),
    wrong,
    passes,
    settles: async (found, count) => {
      await expect
        .poll(async () => {
          await passes(1);
          return found.count();
        }, PATIENCE)
        .toBe(count);
    },
    shut: async () => {
      await context.close();
    },
  };
}

/** Returns the row of the ask about a piece. */
export function row(page: Page, key: string): ReturnType<Page["locator"]> {
  return page.locator(".k-item").filter({ hasText: key });
}

/** Marks the document, so that a test sees by `isKept` whether it is the one that was opened. */
export async function marks(page: Page): Promise<void> {
  await page.evaluate(() => {
    document.body.dataset["kept"] = "yes";
  });
}

/** Returns whether the document is the one that `marks` marked: a page that was loaded again has no mark. */
export async function isKept(page: Page): Promise<boolean> {
  const mark = await page.evaluate(() => document.body.dataset["kept"]);
  return mark === "yes";
}

/** Three asks, each about another piece: a brief to accept, a question with two answers, and a change to sign off. */
export const ACCEPTANCE = waiting(2, "acceptance", { question: "Is the brief right?" });
export const QUESTION = waiting(5, "question", {
  question: "When does it run?",
  options: [
    { key: "night", text: "At night" },
    { key: "day", text: "By day" },
  ],
  recommend: "night",
});
export const SIGN_OFF = waiting(9, "signoff");

/** A day on which the three wait and four pieces are open. */
export const DAY: Work = {
  cards: [
    listed(2, "platform", "waiting_for_yes"),
    listed(5, "platform", "needs_person"),
    listed(9, "storefront", "awaiting_signoff"),
    listed(11, "storefront", "working"),
  ],
  asks: [ACCEPTANCE, QUESTION, SIGN_OFF],
};

/** Returns what answers each command so, keeps it in `sent`, and answers every reading by what the server holds. */
export function commands(answer: object, sent: unknown[] = []): Server["instead"] {
  return ({ to, body }) => {
    const isCommand = to.startsWith("POST");
    if (isCommand) {
      sent.push([to, body]);
    }
    return isCommand ? answer : undefined;
  };
}

/** Returns the envelope of a refusal. */
export function refusal(code: string, kind: string, message: string): object {
  const error = { code, class: kind, message, retryable: false };
  return { ok: false, command: "read", error, fix: "Look again.", next_actions: [] };
}
