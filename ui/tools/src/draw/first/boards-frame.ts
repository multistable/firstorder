// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The canvas's boards of the frame (18) and of what
// stands over the page (14).
import { type Held, PEOPLE, PIECES } from "../content.ts";
import { type Board, esc, everywhere, idsHeld, named, PHONE, section, zone } from "../html.ts";
import { closedCounts } from "../record.ts";
import { emptyNow } from "./ask.ts";
import {
  barNow,
  floated,
  type Found,
  moreMenu,
  morePress,
  personMenu,
  searchOpenDesk,
  searchOpenPhone,
} from "./bar.ts";
import { boardNow, quietLink } from "./board.ts";
import { boardHead, columnsOf, VIEWER } from "./boards-tile.ts";
import { FOUR, fourOf } from "./said.ts";

/** The organisation whose bar board 18 draws, Orchard's and Quarry's: an invented name. */
export const ORGANISATION = "Fernhill";

/** Board 18: the frame, a press as quiet link text, and a page before anything is in it. */
export function frameBoard(): Board {
  const drawn = everywhere((width) => {
    const phone = width <= PHONE;
    const more = phone
      ? '<a class="k-link k-text-m" href="#acts" aria-haspopup="menu" aria-expanded="false">More</a>'
      : '<button class="k-button k-button--quiet k-button--small" type="button" aria-haspopup="menu" aria-expanded="false">More</button>';
    return [
      zone(),
      named(
        phone
          ? "the bar on a phone: the name, Search and Settings as quiet words, the person; beneath, the places, Overview filled"
          : "the bar: the name; Search, the kit's field as a button with its key cap; Settings; the person's mark; beneath, the places, Overview filled",
        barNow(ORGANISATION, VIEWER, "overview", phone),
      ),
      named("inside a project: Projects filled", barNow(ORGANISATION, VIEWER, "projects", phone)),
      named(
        "on Settings: Settings in the ink's full weight, a rule under it; no place filled",
        barNow(ORGANISATION, VIEWER, "settings", phone),
      ),
      named(
        "a press as quiet link text, each in a line of its own: and N more, all of a list, what landed",
        `${quietLink("and 3 more", "more", false)}${quietLink("All 6\u00A0projects", "page-projects")}${quietLink(`${closedCounts().done} landed`, "delivered")}`,
      ),
      named(
        phone ? "More on a phone: link text" : "More at a desk: the kit's quiet button",
        `<div class="row">${more}</div>`,
      ),
      named(
        "a page before anything is in it: one sentence and one act, on the page's ground, in no box",
        emptyNow(
          "Nothing is here yet: make a project, and ask it for its first piece.",
          "New project",
        ),
      ),
    ].join("");
  });
  return {
    file: "18-frame.dc.html",
    title: "18 · The frame",
    heading: "The frame",
    sub: "The bar: the organisation's name, Search, Settings and the person; beneath, Overview and Projects as places. A press that leads on is quiet link text; a page with nothing in it is one sentence and one act.",
    body: section(
      "the bar at each place, a press as quiet link text, More, and an empty page; 1440 and 390, light and dark",
      "DS-KIT-008, DS-SHAPE-004",
      drawn,
    ),
  };
}

// ── Over the page ─────────────────────────────────────────────────────────────────────────────

/** The person every board is read by, as their menu names them. */
const ADDRESS = "ana@fernhill.example";

/** Room under a press for its layer, which floats over the page and moves nothing of it. */
const ROOM = (height: number): string => `<div style="height: ${height}px"></div>`;

/** Returns a piece's head as its page draws it: its key and title; at a desk Pause, Take over and More, on a phone More alone. */
function pieceHead(piece: Held, more: string, phone: boolean): string {
  const acts = phone
    ? more
    : `<button class="k-button k-button--quiet k-button--small" type="button">Pause</button><button class="k-button k-button--quiet k-button--small" type="button">Take over</button>${more}`;
  return `<div class="row" style="justify-content: space-between; flex-wrap: nowrap; align-items: flex-start"><p class="k-text-m" style="margin: 0"><span class="k-mono-key">${idsHeld(piece.key)}</span>\u00A0· ${esc(piece.title)}</p><span class="row" style="flex-wrap: nowrap">${acts}</span></div>`;
}

/** What search finds for "sess" in Orchard's one list: two pieces, no plan and no project. */
const SESS: Found = {
  pieces: [PIECES.atWork, PIECES.sessionIndex].map((piece) => ({
    key: piece.key,
    title: piece.title,
    word: fourOf(piece.role) === null ? "Landed" : FOUR[fourOf(piece.role) ?? "working"],
  })),
  plans: [],
  projects: [],
};

/** Board 14: a small menu over the page, and search. */
export function overBoard(): Board {
  const menus = everywhere((width) => {
    const phone = width <= PHONE;
    return [
      zone(),
      named(
        "the person's menu, under their mark: their name and address, one block of facts with a rule under it; then Sign out",
        `${barNow(ORGANISATION, VIEWER, "overview", phone, { menu: personMenu(PEOPLE[VIEWER], ADDRESS) })}${ROOM(110)}`,
      ),
      named(
        phone
          ? "a piece's More on a phone, opened: Pause and Take over first, then Restart and Close"
          : "a piece's More, opened under it at its end edge: Restart and Close",
        `${pieceHead(PIECES.atWork, floated(morePress(phone, true), moreMenu(phone), "end"), phone)}${ROOM(phone ? 170 : 90)}`,
      ),
    ].join("");
  });
  const choices = everywhere((width) => {
    const phone = width <= PHONE;
    // no screen opens the filter on a phone, so a phone draws it shut
    return [
      zone(),
      phone
        ? named("on a phone the filter shut: no screen opens it there", boardHead(false, phone))
        : named(
            "the plan filter, opened under its press at its start edge, over the board, which it moves not: All plans ticked, the project's plans, the work outside them; one plan's pieces",
            `${boardHead(true, phone)}${boardNow(columnsOf("billing"), VIEWER, phone, "needs")}`,
          ),
    ].join("");
  });
  const search = everywhere((width) => {
    const phone = width <= PHONE;
    const atRest = named(
      "at rest: the bar's field and its key; on a phone, Search",
      barNow(ORGANISATION, VIEWER, "overview", phone),
    );
    const open = phone
      ? named(
          "open on a phone: the sheet, its grip and its field, what it found, to the screen's foot",
          `<div style="padding-bottom: var(--space-32)">${searchOpenPhone(SESS, "sess")}</div>`,
        )
      : named(
          "open at a desk: what was typed in the bar's own field, what it found hanging from it, each row its words and its column's word, the first selected",
          `${barNow(ORGANISATION, VIEWER, "overview", phone, { search: searchOpenDesk(SESS, "sess") })}${ROOM(230)}`,
        );
    const nothing = phone
      ? named(
          "nothing found",
          `<div style="padding-bottom: var(--space-32)">${searchOpenPhone({ pieces: [], plans: [], projects: [] }, "invoce")}</div>`,
        )
      : named(
          "nothing found: one quiet line in the same sheet",
          `${barNow(ORGANISATION, VIEWER, "overview", phone, { search: searchOpenDesk({ pieces: [], plans: [], projects: [] }, "invoce") })}${ROOM(70)}`,
        );
    return [zone(), atRest, open, nothing].join("");
  });
  return {
    file: "14-over-the-page.dc.html",
    title: "14 · Over the page",
    heading: "Over the page",
    sub: "A small menu floats under its press and moves nothing: of acts and facts, or of choices with the one in force ticked. Search hangs from the bar's field at a desk and fills a phone.",
    body: [
      section(
        "a small menu of acts and facts: the person's, a piece's More; 1440 and 390, light and dark",
        "DS-OVER-004",
        menus,
      ),
      section(
        "a small menu of choices: the plan filter, the one in force ticked; 1440 and 390, light and dark",
        "DS-OVER-004",
        choices,
      ),
      section(
        "search: at rest, open, nothing found; 1440 and 390, light and dark",
        "DS-OVER-001, DS-OVER-002",
        search,
      ),
    ].join(""),
  };
}
