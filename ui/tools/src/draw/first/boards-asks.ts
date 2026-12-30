// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The canvas's boards of an ask (04), of a
// short form (20) and of what is in force (21).
import { type Held, PEOPLE, PIECES, PLANS } from "../content.ts";
import { type Board, esc, everywhere, idsHeld, named, PHONE, section, zone } from "../html.ts";
import { type AskNow, askNow, asksNow, confirmNow, formNow, shownOnceNow } from "./ask.ts";
import { barLine, barNow, readingNow } from "./bar.ts";
import { ORGANISATION } from "./boards-frame.ts";
import { VIEWER } from "./boards-tile.ts";

/** The second step of a destroying act, Close of a piece and Remove of a member, where each was pressed. */
function secondStep(): string {
  return everywhere((width) => {
    const phone = width <= PHONE;
    return [
      zone(),
      named(
        "Close of a piece, where it was pressed: one sentence, the box for a reason, Close in the confirmation's red, Cancel",
        confirmNow({
          id: "close-why",
          says: "Closing ends its agent's work; Reopen brings it back.",
          act: "Close",
          reason: true,
          phone,
        }),
      ),
      named(
        "Remove of a member: one sentence, no reason taken",
        confirmNow({
          id: "remove",
          says: `Removing ${PEOPLE.RK} ends their tokens, and what they hold passes to ${PEOPLE.JT}.`,
          act: "Remove",
          reason: false,
          phone,
        }),
      ),
    ].join("");
  });
}

// ── An ask ────────────────────────────────────────────────────────────────────────────────────

/** Returns a piece as an ask names it: its key, a link to its page, and its title. */
function askedPiece(piece: Held): string {
  return `<a class="k-link" href="#piece"><span class="k-mono-s">${idsHeld(piece.key)}</span></a> ${esc(piece.title)}`;
}

/** Orchard's question to AM, by the one pattern. */
export function questionAsk(out = false): AskNow {
  return {
    thing: askedPiece(PIECES.question),
    wants: "your answer",
    wait: PIECES.question.clock,
    why: "How many sends in an hour before a reset link is refused?",
    answers: [{ say: "Five an hour", filled: true }, { say: "Ten an hour" }, { say: "No limit" }],
    out,
  };
}

/** Returns an ask on Overview and on its thing's own page. */
function onEachPage(): string {
  return everywhere((width) => {
    const phone = width <= PHONE;
    const signOff: AskNow = {
      thing: askedPiece(PIECES.signOff),
      wants: `${PEOPLE.JT}'s sign-off`,
      wait: PIECES.signOff.clock,
      why: "Revision 3: 6 of 6 checks green, read twice.",
      answers: [{ say: "Sign off", filled: true }, { say: "Ask for changes" }],
      to: PEOPLE.JT,
    };
    return [
      zone(),
      named(
        "on Overview: the thing, what it wants of you and its wait; one line of why; its answers, the recommended one filled; another's answers off, with whose they are",
        asksNow([askNow(questionAsk(), phone), askNow(signOff, phone)]),
      ),
      named(
        "on the thing's own page: what it wants, in bold, and its wait",
        `<ul class="k-items">${askNow({ ...questionAsk(), thing: null }, phone)}</ul>`,
      ),
    ].join("");
  });
}

/** Returns an ask's answers: off, one that takes a value, and one that is a command. */
function itsAnswers(): string {
  return everywhere((width) => {
    const phone = width <= PHONE;
    const budget: AskNow = {
      thing: `<a class="k-link" href="#plan">${esc(PLANS.billing.name)}</a>`,
      wants: "your word on its budget",
      wait: "20 min",
      why: "$100 of $100 is spent, with three pieces still open. Nothing more starts until you say.",
      answers: [{ say: "Raise", filled: true }, { say: "Hold" }],
      takes: { answer: "Raise", label: "New budget", value: "150" },
    };
    const month: AskNow = {
      thing: "This month's budget",
      wants: "$2,500 of $2,500 spent",
      wait: "20 min",
      why: "No work begins until it is raised.",
      answers: [],
      command: "firstorder policy limit put --dollars-a-month 3000",
    };
    return [
      zone(),
      named(
        "its answers off, out of reach: its wait and each answer hatched",
        `<ul class="k-items">${askNow(questionAsk(true), phone)}</ul>`,
      ),
      named(
        "an answer that takes a value, pressed: in its answers' place one field, the filled act and Cancel",
        `<ul class="k-items">${askNow(budget, phone)}</ul>`,
      ),
      named(
        "an answer that is a command to copy: the command, its flags held with their values, and Copy",
        `<ul class="k-items">${askNow(month, phone)}</ul>`,
      ),
    ].join("");
  });
}

/** Board 04: an ask, the one pattern of every page. */
export function asksBoard(): Board {
  return {
    file: "04-needs-you.dc.html",
    title: "04 · An ask",
    heading: "An ask",
    sub: "One pattern on every page: the thing, what it wants of its person and its wait; one line of why; its answers, the recommended one filled. Another's answers are off; out of reach they are hatched; an answer may take a value, or be a command to copy. A destroying act's second step stands where it was pressed.",
    body: [
      section(
        "the one pattern, on Overview and on the thing's own page; 1440 and 390, light and dark",
        "DS-ATTN-001, DS-ATTN-002",
        onEachPage(),
      ),
      section(
        "its answers off, an answer that takes a value, a command to copy; 1440 and 390, light and dark",
        "DS-ATTN-002, DS-COND-001",
        itsAnswers(),
      ),
      section(
        "the second step: one sentence, a reason where one is taken, the act in red, Cancel; 1440 and 390, light and dark",
        "DS-KIT-006",
        secondStep(),
      ),
    ].join(""),
  };
}

// ── A short form, and a value shown once ──────────────────────────────────────────────────────

/** Returns the short forms, each where its press stood. */
function shortForms(): string {
  return everywhere((width) => {
    const phone = width <= PHONE;
    return [
      zone(),
      named(
        "New project, where its press stood: its field, Create and Cancel beside it",
        formNow({
          title: "New project",
          fields: [{ id: "name", label: "Name" }],
          act: "Create",
          phone,
          replacesPress: true,
        }),
      ),
      named(
        "New piece: a box for what is wanted, and a choice of plan",
        formNow({
          title: "New piece",
          fields: [
            { id: "want", label: "What do you want?", box: true },
            {
              id: "plan",
              label: "Plan",
              choices: {
                options: ["Outside any plan", PLANS.signIn.name, PLANS.billing.name],
                chosen: 0,
              },
            },
          ],
          act: "Create",
          phone,
          replacesPress: true,
        }),
      ),
      named(
        "Invite a member",
        formNow({
          title: "Invite a member",
          fields: [
            { id: "email", label: "Email" },
            {
              id: "role",
              label: "Role",
              choices: { options: ["Admin", "Engineer", "Member"], chosen: 1 },
            },
          ],
          act: "Invite",
          phone,
          replacesPress: true,
        }),
      ),
      named(
        "a field's help line: a member's role on one project, under the organisation's role",
        formNow({
          fields: [
            {
              id: "member-role",
              label: "Role",
              choices: { options: ["Admin", "Engineer", "Member"], chosen: 2 },
              help: "Engineer on Orchard",
            },
          ],
          act: "Save",
          phone,
        }),
      ),
    ].join("");
  });
}

/** Returns the values shown once. */
function shownOnce(): string {
  return everywhere((width) => {
    const phone = width <= PHONE;
    const pool = "fo_pool_fernhill_9Jc4Vn2Lw6Hs3Bz8";
    return [
      zone(),
      named(
        "an invitation's link: the sentence, the value, broken only after a slash, Copy",
        shownOnceNow(
          `No message is sent: pass this link to ${PEOPLE.MO} yourself. It is shown once.`,
          "https://app.firstorder.example/fernhill/join/4HT2-8KQW",
          phone,
        ),
      ),
      named(
        "a token",
        shownOnceNow("It is shown once.", "fo_person_fernhill_5Gm3Xr8Pd2Kq7Ty1", phone),
      ),
      named(
        "a pool's token, then the command that runs it",
        `${shownOnceNow("The pool reads its token from FIRSTORDER_TOKEN. It is shown once.", pool, phone)}${shownOnceNow("Run this on a machine of the cluster that will hold the pool.", "firstorder pool run orchard-builds", phone)}`,
      ),
    ].join("");
  });
}

/** Board 20: a short form where its press stood, a field's help line, and a value shown once. */
export function formsBoard(): Board {
  return {
    file: "20-forms.dc.html",
    title: "20 · A short form, and a value shown once",
    heading: "A short form, and a value shown once",
    sub: "A short form is a page's state where its press stood, never a dialog: one or two fields, one filled act and Cancel beside it, at one width. A value shown once is one sentence, the value, and Copy.",
    body: [
      section(
        "a short form: its title, its fields, its act and Cancel; a field's help line; 1440 and 390, light and dark",
        "DS-SHAPE-004",
        shortForms(),
      ),
      section(
        "a value shown once: the sentence, the value, Copy; 1440 and 390, light and dark",
        "DS-KIT-009",
        shownOnce(),
      ),
    ].join(""),
  };
}

// ── What is in force, out of reach, still reading ─────────────────────────────────────────────

/** Board 21: the quiet lines under the bar, the one word Reading, and an ask out of reach. */
export function inForceBoard(): Board {
  const drawn = everywhere((width) => {
    const phone = width <= PHONE;
    const offline = barLine(["Offline", "showing 10:02"], "Try again", phone);
    return [
      zone(),
      named(
        "paused: a quiet line under the bar, since when and by whom",
        barNow(ORGANISATION, VIEWER, "overview", phone, {
          lines: [barLine([`Paused since 09:40 by ${PEOPLE.AM}`], undefined, phone)],
        }),
      ),
      named(
        "the month spent, for a reader who is not given its ask",
        barNow(ORGANISATION, VIEWER, "overview", phone, {
          lines: [barLine(["This month's budget is spent"], undefined, phone)],
        }),
      ),
      named(
        "out of reach: the quiet line and Try again; an ask's wait and answers hatched",
        `${barNow(ORGANISATION, VIEWER, "overview", phone, { lines: [offline] })}${asksNow([askNow(questionAsk(true), phone)])}`,
      ),
      named(
        "still reading: the one word under the bar, the page's body this alone",
        `${barNow(ORGANISATION, VIEWER, "overview", phone)}${readingNow()}`,
      ),
    ].join("");
  });
  return {
    file: "21-in-force.dc.html",
    title: "21 · What is in force, out of reach, still reading",
    heading: "What is in force, out of reach, still reading",
    sub: "What holds for the whole organisation is a quiet line under the bar, never a banded plate. Out of reach, what was last read is hatched. A page not read yet says one word.",
    body: section(
      "paused, the month spent, out of reach, reading; 1440 and 390, light and dark",
      "DS-ATTN-002, DS-COND-001, DS-COND-003",
      drawn,
    ),
  };
}
