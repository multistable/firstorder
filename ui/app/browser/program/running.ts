// SPDX-License-Identifier: Apache-2.0
// The built program's `up` as a person runs it at a terminal, for the test of the program: where it serves and
// where its person signs in, and their laptop, which calls it by the token that `up` leaves in their
// credentials file.
import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";

import * as cards from "firstorder/api/cards";
import type { KnownAddressee, KnownAskKind, KnownNeed } from "firstorder/contracts/commands";
import type { Answered, Refused } from "firstorder/contracts/committed";
import type { Refusal } from "firstorder/contracts/refusal";

/** The program did not say what it owes, or refused a call of the laptop's. */
class Failed extends Error {}

/** What the test does as the laptop of the person who runs `up`: what an agent on it may do, which is to take no yes of theirs. */
export interface Laptop {
  /** Makes a piece, which says what it asks for where that is given, and returns its id. */
  readonly makes: (title: string, body?: string) => Promise<string>;
  /** Puts an ask on a piece, for everyone on it, and returns the ask's id. */
  readonly asks: (card: string, kind: KnownAskKind, question: string) => Promise<string>;
  /** Answers a question on a piece. */
  readonly answers: (card: string, ask: string) => Promise<void>;
  /** Writes a comment on a piece, for everyone on it. */
  readonly comments: (card: string, body: string) => Promise<void>;
  /** Pauses a piece. */
  readonly pauses: (card: string) => Promise<void>;
  /** Returns a piece's key. */
  readonly keyOf: (card: string) => Promise<string>;
  /** Returns the role of a piece: what the column that it stands in means to the program. */
  readonly role: (card: string) => Promise<string>;
  /** Returns the sentence by which the program says where a piece stands. */
  readonly standing: (card: string) => Promise<string>;
  /** Returns what the program says of a piece that it does not show. */
  readonly refusal: (card: string) => Promise<string>;
}

/** `up` as it runs. */
export interface Running {
  /** Waits until it serves, and returns where, with the address that signs its person in, once and for a minute. */
  readonly says: () => Promise<{ readonly origin: string; readonly opens: string }>;
  /** Returns the laptop of its person, once it serves. */
  readonly laptop: () => Laptop;
  /** Asks it to end, waits until it did, and removes its folder. */
  readonly ends: () => Promise<void>;
}

/** The organisation that `up` makes. */
const ORG = "local";

/** The one answer that each question offers. */
const ANSWER = { key: "here", text: "Here" };

/** Fails where a command was refused. */
function taken(answer: Answered | Refused): void {
  if (!answer.ok) {
    throw new Failed(answer.error.message);
  }
}

/** Returns what a call read, or fails where it was refused. */
function read<Result>(
  answer:
    | { readonly ok: true; readonly result: Result }
    | { readonly ok: false; readonly error: Refusal },
): Result {
  if (!answer.ok) {
    throw new Failed(answer.error.message);
  }
  return answer.result;
}

/** Returns where a command about a piece goes, under a key of its own. */
function at(card: string): { readonly org: string; readonly card: string; readonly key: string } {
  return { org: ORG, card, key: crypto.randomUUID() };
}

/** Returns the laptop that calls the program at an origin by the first token of a credentials file. */
function laptopOf(url: string, file: string): Laptop {
  const token = /^token = "([^"]+)"$/mu.exec(readFileSync(file, "utf8"))?.[1];
  if (token === undefined) {
    throw new Failed("`up` left no token in the credentials file");
  }
  const credentials = { url, token };
  return {
    makes: async (title, body = "") => {
      const id = crypto.randomUUID();
      const made = { id, title, body, board: "main", tags: [] };
      taken(await cards.create(credentials, { org: ORG, key: crypto.randomUUID() }, made));
      return id;
    },
    asks: async (card, kind, question) => {
      const ask = crypto.randomUUID();
      const put = {
        ask,
        kind,
        to: "everyone" satisfies KnownAddressee,
        question,
        options: kind === "question" ? [ANSWER] : [],
        reversible: true,
        blocking: false,
        need: "product_decision" satisfies KnownNeed,
      };
      taken(await cards.ask(credentials, at(card), put));
      return ask;
    },
    answers: async (card, ask) => {
      taken(await cards.answer(credentials, at(card), { ask, option: ANSWER.key }));
    },
    comments: async (card, body) => {
      taken(await cards.comment(credentials, at(card), { comment: crypto.randomUUID(), body }));
    },
    pauses: async (card) => {
      taken(await cards.pause(credentials, at(card), {}));
    },
    keyOf: async (card) => read(await cards.read(credentials, { org: ORG, card })).key,
    role: async (card) => read(await cards.read(credentials, { org: ORG, card })).role,
    standing: async (card) => read(await cards.why(credentials, { org: ORG, card })).says,
    refusal: async (card) => {
      const answer = await cards.read(credentials, { org: ORG, card });
      if (answer.ok) {
        throw new Failed("the program shows a piece that the test did not make");
      }
      return answer.error.message;
    },
  };
}

/** Starts the program's `up` at a terminal that `script` makes, which needs none of its own, in a folder with a home and a repository. Its first line is its own process's number, to which the end is asked: `script` would leave it two seconds, and then end it by force. Its log goes to a file. */
function started(program: string, folder: string): ChildProcess {
  const [home, repository, programs] = ["home", "repository", "programs"].map((name) =>
    join(folder, name),
  );
  for (const made of [home, join(repository ?? "", ".git"), programs]) {
    mkdirSync(made ?? "", { recursive: true });
  }
  const nowhere = "http://127.0.0.1:1";
  const command = 'echo $$; exec "$UP_PROGRAM" up 2>"$UP_LOG"';
  const asked = ["--quiet", "--return", "--flush", "--command", command, "/dev/null"];
  return spawn("/usr/bin/script", asked, {
    cwd: repository,
    env: {
      HOME: home,
      USER: "ada",
      PATH: programs,
      XDG_CACHE_HOME: process.env["XDG_CACHE_HOME"] ?? join(homedir(), ".cache"),
      HTTPS_PROXY: nowhere,
      ALL_PROXY: nowhere,
      UP_PROGRAM: program,
      UP_LOG: join(folder, "log"),
    },
    // the input stays open and holds nothing: its end would be sent on to the terminal
    stdio: ["pipe", "pipe", "inherit"],
  });
}

/** Returns the address that a line of `up` says, where it is the line named. A line that is another is not told, since one of them signs its person in. */
function addressIn(line: string, named: "listening" | "opens"): string {
  const said: unknown = JSON.parse(line);
  const isLine = typeof said === "object" && said !== null && "said" in said && "address" in said;
  if (isLine && said.said === named) {
    return String(said.address);
  }
  throw new Failed(`\`up\` says something else where it owes the line \`${named}\``);
}

/** Runs the program at a path, which was built with the bundle. */
export function runs(program: string | undefined): Running {
  if (program === undefined) {
    throw new Failed("give the path of the built program in the variable FIRSTORDER");
  }
  const folder = mkdtempSync(join(tmpdir(), "firstorder-"));
  const child = started(program, folder);
  const lines = child.stdout === null ? undefined : createInterface(child.stdout);
  const said = lines?.[Symbol.asyncIterator]();
  let origin = "";
  let pid = 0;
  const line = async (): Promise<string> => {
    const next = await said?.next();
    if (next === undefined || next.done === true) {
      throw new Failed(`\`up\` ended early: ${readFileSync(join(folder, "log"), "utf8")}`);
    }
    return next.value;
  };
  return {
    says: async () => {
      pid = Number(await line());
      origin = `http://${addressIn(await line(), "listening")}`;
      return { origin, opens: addressIn(await line(), "opens") };
    },
    laptop: () => laptopOf(origin, join(folder, "home/.config/firstorder/credentials.toml")),
    ends: async () => {
      if (child.exitCode === null) {
        const ended = once(child, "exit");
        if (pid > 0) {
          process.kill(pid, "SIGTERM");
        } else {
          child.kill("SIGTERM");
        }
        await ended;
      }
      rmSync(folder, { recursive: true, force: true });
    },
  };
}
