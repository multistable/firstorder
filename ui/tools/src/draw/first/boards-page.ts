// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The canvas's boards of a comment (13), of a
// plan's page (15) and of a project's (03).
import { type Held, PEOPLE, PIECES, piecesOf, PLANS } from "../content.ts";
import {
  type Board,
  esc,
  everywhere,
  grid,
  idsHeld,
  named,
  PHONE,
  section,
  zone,
} from "../html.ts";
import { RECORD } from "../record.ts";
import { type AskNow } from "./ask.ts";
import { rowNow } from "./board.ts";
import { questionAsk } from "./boards-asks.ts";
import { boardHead, VIEWER } from "./boards-tile.ts";
import {
  answeredNow,
  briefNow,
  closedPieceHeadNow,
  commentBoxNow,
  commentNow,
  dayNow,
  decidedNow,
  paneAskNow,
  paneGroupNow,
  paneLinksNow,
  paneNow,
  planHeadNow,
  planLineNow,
  planLiveNow,
  plansNow,
  revisionAskNow,
  tableGroupNow,
} from "./page.ts";
import { ageOf, FOUR, fourOf, saidOf } from "./said.ts";
import { callNow, foldNow, noteNow, thoughtNow } from "./stream.ts";

// ── A plan's page and a project's ─────────────────────────────────────────────────────────────

/** Returns a page of a stream and a pane, as a plan's page lays them out at a desk: the stream two thirds, the pane a third, ruled off. */
function withPane(stream: string, pane: string): string {
  return `<div style="display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 1fr); gap: var(--space-24)"><div class="col">${stream}</div><aside class="col" style="border-left: var(--line-hair) solid var(--rule); padding-left: var(--space-16)">${pane}</aside></div>`;
}

/** Returns a piece's key, a link to its page, as a plan's stream names it. */
function keyLink(piece: Held): string {
  return `<a class="k-link" href="#piece"><span class="k-mono-s">${idsHeld(piece.key)}</span></a>`;
}

/** Faster sign-in's head, as its page draws it today. */
function signInHead(phone: boolean): string {
  return planHeadNow({
    project: "Orchard",
    title: PLANS.signIn.name,
    aim: "A returning user is signed in within a second, on every device.",
    landed: `${PLANS.signIn.done} landed`,
    said: [`next: ${PLANS.signIn.milestone.name}`, `$${PLANS.signIn.spent} of $400`],
    phone,
  });
}

/** Revision 4 of Faster sign-in, asked of AM. */
const REVISION: AskNow = {
  thing: "Revision 4",
  wants: "your acceptance",
  wait: PLANS.signIn.atPlan,
  why: "The reports move off the old column in January, so its reads can end then.",
  answers: [{ say: "Accept", filled: true }, { say: "Ask for changes" }],
};

/** What revision 4 changes. */
const REVISION_CHANGES: readonly (readonly ["+" | "−", string])[] = [
  ["+", "Read the new table only, after the reports move"],
  [
    "−",
    `<span class="k-mono-s">${idsHeld(PIECES.justStarted.key)}</span> ${esc(PIECES.justStarted.title)}`,
  ],
  ["+", "Milestone: pilot"],
];

/** Returns what the planner worked, opened under its press: its notes, each with its calls, as a piece's trace draws them. */
function plannerWork(phone: boolean): string {
  return [
    noteNow("Reading the words since revision 3", "13:05", {
      trace: true,
      folds: true,
      open: true,
      phone,
    }),
    foldNow([callNow({ verb: "read", object: "3 comments", at: "13:05" })], phone),
    noteNow("Reading what landed since revision 3", "13:12", {
      trace: true,
      folds: true,
      open: true,
      phone,
    }),
    foldNow(
      [
        callNow({ verb: "read", object: `${PIECES.sessionIndex.key}'s pull request`, at: "13:12" }),
        thoughtNow(
          "The reports still read the old column, so the new table cannot be read alone before January.",
          "13:16",
        ),
      ],
      phone,
    ),
    noteNow("Writing revision 4", "13:30", { trace: true, folds: true, open: true, phone }),
    foldNow([callNow({ verb: "handed in", object: "revision 4", at: "13:39" })], phone),
  ].join("");
}

/** Returns Faster sign-in's stream today: its days, what landed and was decided, its comments, the planner's summary, the live line. */
function signInStream(worked: string | null): string {
  return [
    `<p style="margin: 0"><a class="k-link k-text-s" href="#earlier">earlier</a></p>`,
    `<div class="k-trace">`,
    dayNow("18 Dec"),
    planLineNow(`Revision 3 · accepted by ${esc(PEOPLE.AM)}`, "10:00", true),
    dayNow("22 Dec"),
    planLineNow(`${keyLink(PIECES.sessionIndex)} landed`, "15:10", false),
    commentNow({
      who: "MO",
      name: PEOPLE.MO,
      at: "16:02",
      words: "Can the passkey go before the beta?",
      reaches: "reached the planner at 16:03",
    }),
    dayNow("Today"),
    answeredNow(
      "Keep the old column until the reports move?",
      PEOPLE.AM,
      "11:30",
      "Keep it: the reports still read it, and they move in January.",
    ),
    commentNow({
      who: "P",
      agent: true,
      name: "The planner",
      at: "13:40",
      words: `${PIECES.atWork.key} is moving sessions to the new table, and ${PIECES.justStarted.key} reads and writes both beside it. Revision 4 reads the new table only once the reports move, which drops ${PIECES.justStarted.key}, and adds the milestone pilot.`,
      worked: { took: "35 min", open: worked },
    }),
    planLiveNow("Reading the sessions tests' results", "14:15"),
    `</div>`,
  ].join("");
}

/** Returns Faster sign-in's pane: its pieces by the four columns' words, Needs a person first, an ask of the reader as its item. */
function signInPane(): string {
  const groups = (["needs", "working", "waiting", "landing"] as const)
    .map((column) => {
      const pieces = piecesOf("signIn").filter((piece) => fourOf(piece.role) === column);
      const asks = pieces.filter((piece) => saidOf(piece, VIEWER, true).mine);
      const rows = pieces
        .filter((piece) => !asks.includes(piece))
        .map((piece) => {
          const said = saidOf(piece, VIEWER, true);
          return {
            key: piece.key,
            title: piece.title,
            mark: said.mark.replace('class="k-mark ', 'class="k-mark k-mark--small '),
            said: said.words.join(" · "),
            mono: said.live,
            age: ageOf(piece),
          };
        });
      return pieces.length === 0
        ? ""
        : paneGroupNow(
            FOUR[column],
            asks.map(() => paneAskNow(questionAsk())),
            rows,
          );
    })
    .filter((group) => group !== "");
  return paneNow(groups);
}

/** Faster sign-in's Brief, its lists. */
function signInBrief(): string {
  return briefNow({
    revision: `revision 3 · accepted 18 Dec 10:00 by ${PEOPLE.AM}`,
    owner: PEOPLE.MO,
    engineer: PEOPLE.AM,
    lists: [
      ["Aim", ["A returning user is signed in within a second, on every device."]],
      [
        "Done when",
        ["A sign-in answers in under a second at peak.", "A session survives a release."],
      ],
      [
        "Pieces",
        [
          `<a class="k-link" href="#brief-landed" aria-expanded="false">${PLANS.signIn.done} landed</a>`,
        ],
      ],
      ["Not doing", ["a new sign-in page"]],
      [
        "Decided",
        [
          decidedNow(
            "Keep the old column until the reports move?",
            "Keep it: the reports still read it, and they move in January.",
            `${PEOPLE.AM} · today`,
          ),
        ],
      ],
      [
        "Learned",
        RECORD.filter((one) => one.piece?.plan === "signIn" && one.taught !== undefined).map(
          (one) => `${keyLink(PIECES.sessionIndex)} ${esc(one.taught ?? "")}`,
        ),
      ],
    ],
  });
}

/** Returns Faster sign-in's pane as a phone opens it: a sheet, with its grip, that holds what is shown. */
function signInSheet(shown: string): string {
  return `<div class="k-sheet" role="dialog" aria-label="${esc(PLANS.signIn.name)}"><span class="k-sheet-grip"></span>${shown}</div>`;
}

/** Board 15: a plan's page. */
export function planBoard(): Board {
  const today = everywhere((width) => {
    const phone = width <= PHONE;
    const ask = `<ul class="k-items">${revisionAskNow(REVISION, REVISION_CHANGES, phone)}</ul>`;
    const box = commentBoxNow("Your words reach the planner before its next revision.", phone);
    const stream = `${signInStream(null)}${ask}${box}`;
    return [
      zone(),
      phone
        ? named(
            "on a phone: the head, More alone; two quiet links open the pane, Pieces with what waits on you; the stream, the ask and the box",
            `${signInHead(true)}${paneLinksNow(1)}${stream}`,
          )
        : named(
            "the head: where it stands, its title and acts, its aim, what landed, what is next and its spend; its stream by day; beside it the pane, its pieces by the board's words, an ask of yours as its item",
            `${signInHead(false)}${withPane(stream, signInPane())}`,
          ),
    ].join("");
  });
  const pane = everywhere((width) => {
    const phone = width <= PHONE;
    const pieces = phone ? signInSheet(signInPane()) : signInPane();
    const brief = phone
      ? signInSheet(paneNow([signInBrief()], true))
      : paneNow([signInBrief()], true);
    return [
      zone(),
      grid(width, 2, [
        named(phone ? "the pane as a sheet from its link: Pieces" : "the pane: Pieces", pieces),
        named(phone ? "the same sheet: Brief, its lists" : "the pane: Brief, its lists", brief),
      ]),
    ].join("");
  });
  return {
    file: "15-plans.dc.html",
    title: "15 · A plan's page",
    heading: "A plan's page",
    sub: "A plan's stream by day: what landed, what was decided, its comments, the planner's summary and what it worked, the live line; a revision as an ask; the box. Beside it the pane, Pieces and Brief.",
    body: [
      section(
        "Faster sign-in today: the head, the stream, a revision's ask, the box, the pane; 1440 and 390, light and dark",
        "DS-PLAN-003, DS-ATTN-001, DS-COMMENT-001, DS-COMMENT-002",
        today,
      ),
      section(
        "the pane: its pieces, and its Brief; on a phone a sheet; 1440 and 390, light and dark",
        "DS-ATTN-001, DS-OVER-001",
        pane,
      ),
    ].join(""),
  };
}

/** Board 13: a comment, the planner's work under its press, the box, and a page once closed. */
export function commentsBoard(): Board {
  const drawn = everywhere((width) => {
    const phone = width <= PHONE;
    const piece = PIECES.atWork;
    const sent = `<div class="k-trace">${commentNow({ who: "AM", name: PEOPLE.AM, at: "13:59", words: "Keep the old column's writes until the release after.", reaches: "reached the agent at 13:59" })}${commentNow({ who: "AM", name: PEOPLE.AM, at: "14:20", words: "Run the backfill at the peak hour's rate.", reaches: "not yet reached" })}</div>${commentBoxNow("Your words reach the agent before it acts again.", phone)}`;
    const answered = `<div class="k-trace">${dayNow("Today")}${answeredNow("Keep the old column until the reports move?", PEOPLE.AM, "11:30", "Keep it: the reports still read it, and they move in January.")}</div>`;
    const work = `<div class="k-trace">${commentNow({ who: "P", agent: true, name: "The planner", at: "13:40", words: `Revision 4 reads the new table only once the reports move, which drops ${PIECES.justStarted.key}.`, worked: { took: "35 min", open: `<div class="k-trace">${plannerWork(phone)}</div>` } })}</div>`;
    const closedPlan = `<div class="k-trace">${commentNow({ who: "P", agent: true, name: "The planner", at: "15:30", words: "Every session is read from the new table. Next time I would price the pieces that a revision adds." })}${planLineNow("The plan closed", "15:30", false)}</div>`;
    const closedPiece = `${closedPieceHeadNow({ project: "Orchard", plan: PLANS.signIn.name, key: PIECES.sessionIndex.key, title: PIECES.sessionIndex.title, how: "Landed", when: "22 Dec 15:10", phone })}${commentBoxNow(null, phone)}`;
    return [
      zone(),
      grid(width, 2, [
        named(
          `on a piece's page: a comment that reached the agent, one not yet reached, and the box, which says where its words go (${piece.key})`,
          sent,
        ),
        named(
          "an answered question's line, under its day: the question and who answered, in bold; the answer beneath",
          answered,
        ),
      ]),
      named("the planner's summary, and what it worked opened under its press", work),
      grid(width, 2, [
        named(
          "a plan once closed: its stream ends with the planner's last words and a line",
          closedPlan,
        ),
        named(
          "a piece once closed: how and when, Reopen, and the box with Send filled",
          closedPiece,
        ),
      ]),
    ].join("");
  });
  return {
    file: "13-comments.dc.html",
    title: "13 · A comment, and what the planner worked",
    heading: "A comment, and what the planner worked",
    sub: "Who, when, the words, and whether they reached their agent; an answered question's line; the planner's summary and its worked press; the box docked under a stream; a plan and a piece once closed.",
    body: section(
      "reached and not yet reached, an answer's line, the worked press opened, the box, a closed plan and piece; 1440 and 390, light and dark",
      "DS-COMMENT-001, DS-COMMENT-002, DS-TRACE-001",
      drawn,
    ),
  };
}

/** Board 03: a project's page, its plans and its table by plan. */
export function projectBoard(): Board {
  const drawn = everywhere((width) => {
    const phone = width <= PHONE;
    const plans = plansNow([
      {
        title: PLANS.signIn.name,
        progress: `${PLANS.signIn.done} landed · next: ${PLANS.signIn.milestone.name}`,
        state: "Revision 4 · your acceptance",
        mine: true,
      },
      {
        title: PLANS.billing.name,
        progress: `${PLANS.billing.done} landed · next: ${PLANS.billing.milestone.name}`,
        state: "",
        mine: false,
      },
    ]);
    const line = boardHead(false, phone, 1);
    const groups = (["signIn", "billing", "none"] as const)
      .map((plan) =>
        tableGroupNow(
          PLANS[plan].name,
          plan !== "none",
          piecesOf(plan).map((piece) => rowNow(piece, VIEWER)),
        ),
      )
      .join("");
    const said = phone
      ? "its pieces as a table, by plan: a row's state whole, wrapping where it is long"
      : "its pieces as a table: a group for each plan, its head the plan's title, a link, and its count; last the pieces outside any plan";
    return [
      zone(),
      named(
        "its Plans: each plan's title, what landed and what is next, and what it waits on, yours in amber; New plan",
        plans,
      ),
      named(said, `${line}<div class="col" style="gap: var(--space-24)">${groups}</div>`),
    ].join("");
  });
  return {
    file: "03-group-head.dc.html",
    title: "03 · A project's plans, and its table by plan",
    heading: "A project's plans, and its table by plan",
    sub: "A project's Plans section, a row a plan; its pieces as a table grouped by plan, each group's head its plan's title and its count. A head neither folds nor stays in view.",
    body: section(
      "Orchard: its Plans, and its table by plan; 1440 and 390, light and dark",
      "DS-LIST-002, DS-KIT-011",
      drawn,
    ),
  };
}
