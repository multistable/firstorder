# A page and its port

A page of the app is drawn from one value, its port: a type that says what the page draws and what it may do. Two things stand behind the port. The signed boards' own data stand there for the check that holds the page to its boards, and an adapter that makes the TypeScript client's calls stands there for a reader. The page is the same code for both, and cannot tell which it was given.

## Without it

A page that calls the server where it draws is seen in a state only where a server is in that state. So its states are held to their boards by eye alone, one after the other. What the server does not answer yet is found late, as a hole in a finished page, or is filled with a value that somebody made up and a reader takes for a fact. And a press does whatever its handler reaches, so no test says that Pause pauses.

## The files of a page

A page stands in a folder of its own, `ui/app/src/pages/<page>/`. The page of a piece is the one to copy.

| File | What it holds |
|---|---|
| [`port.ts`](../../ui/app/src/pages/piece/port.ts) | the port: the facts, and the acts |
| [`invented.ts`](../../ui/app/src/pages/piece/invented.ts) | a port for each state, whose facts are what the state's signed board draws |
| [`states.tsx`](../../ui/app/src/pages/piece/states.tsx) | the list that the check reads: each state's name, its board, and the page drawn from its port |
| [`piece.tsx`](../../ui/app/src/pages/piece/piece.tsx) | the page: the frame, the body, and what the page keeps between two presses |
| [`body.tsx`](../../ui/app/src/pages/piece/body.tsx) and the parts beside it | what is drawn, at a desk and on a phone, with no hook; a state that is laid out in a way of its own has a folder for that, as `working/`, and so have the acts that stand together, as [`acts/`](../../ui/app/src/pages/piece/acts/head.tsx) |
| [`words.ts`](../../ui/app/src/pages/piece/words.ts) | words for the facts, a function each: who wrote, what a line says, the money. The page's other words stand in the parts that draw them |
| [`adapter/`](../../ui/app/src/pages/piece/adapter/adapter.ts) | the port by the client's calls, and `lacking.ts`, what it does not get from the server yet |
| [`page.ts`](../../ui/app/src/pages/piece/page.ts) | what the table of addresses takes: the page, or `UNBUILT` |

What every page shares stands in `ui/app/src/shell/`: the frame, the part of the port that it draws, and with it the quiet line of what is in force for everyone ([`port.ts`](../../ui/app/src/shell/port.ts)), how a page takes an act ([`holding.tsx`](../../ui/app/src/shell/holding.tsx)), what an adapter calls the server with ([`calls.ts`](../../ui/app/src/shell/calls.ts): the lines about a card, what a reading gives, what a refusal and a fault become, the sender of the page's commands, and each command that more than one page sends), how a page fits its window, and the size of its buttons at each width ([`fit.ts`](../../ui/app/src/shell/fit.ts)), how an instant is said ([`when.ts`](../../ui/app/src/shell/when.ts)), how the lines of a list are told apart ([`keys.ts`](../../ui/app/src/shell/keys.ts)). Sign-in alone has no frame, since nobody is signed in there yet.

## The port

- **A fact is a value, and the page finds the words for it.** An instant is as the server writes one, and money is a number. What a person or an agent wrote is passed as it was written.
- **Where a page stands in one of several ways, the port has a closed list of them,** each kind with the facts that it alone has. The page matches the kind with a `switch` that has no `default`, so that a kind added to the list does not compile until the page draws it.
- **An act is one function, and each press that acts calls one.** It ends as `"done"` or as the refusal that the server gave, and never throws.
- **An act that the page stands without is optional,** and the page draws its press only where the port gives it.
- **Which acts the reader may take is a fact too,** as `may` of a piece's port: the reader's role, and whether they may take each act. Whoever an ask is put to may answer it, whatever their role holds.

## The page

- **The body is a function of the port, the page's width and what the page holds,** and uses no hook, so that a test draws any moment of it, and takes any press of it, with no browser.
- **A press that acts goes through `take`, which `takes` writes in one call, and one that opens something through `turns`.** `take` names the place on the page where the act was taken and what the act is called, and takes no other act until that one ends. From the press to the answer the act is sending: `Presses` draws its mark in the place of every press that stood there, so that none is pressed twice, and the kit reads the mark out and gives it the focus that the press had. What follows goes by the server's answer and never before it. An act that is done uses up only what it was sent: words written since the press stay.
- **A refusal stands where the act was taken,** by `RefusedAt`, and in the ask itself where it was an answer, by `refusedAt`. It says the server's words alone: its message and its code, and, but in a list, its details and what to do next. It belongs to the reading that the reader pressed on: it goes as the next act is taken, as "Read it again" is pressed, and as the page is given its next port. An act that is on its way as the next port comes stays at its own place, and the place of an ask's answers is named by the ask's id, so that what became of an answer is never said of another ask. What the server says to do is drawn only where it speaks to a person, as at the sign-in; of a command it speaks to a program, and the page offers a press in its place, by `Answers`: "Read it again" where another reading can help, which is after a refusal of the class `conflict` or `not_found`, and else the answers as they stood. Where the answers stay the question stays, with the refusal beneath it; where that press takes their place, the refusal takes the question's. `isOver` says which.
- **An act that the reader may not take is off, in its place, and says why** (DS-KIT-002): which role it is, and which act. `Buttons` draws it so, each act where it stands when it is not off, and acts side by side that are off for one cause have one reason beneath them, which names each: `off` of an `Answer` is that cause and the act's word, and `because` writes the sentence, for `MenuAct` and `CommentBox` too. Whoever may not comment is not asked to write: the box's field is off as its Send is, and the reason stands where it says when words arrive.
- **What opens or shuts a step says at which place the step takes its act.** The step then stays while that act is under way, and its refusal goes as it is shut, so that a step opened anew shows none.
- **What a press opens or brings in takes the focus,** by the kit's own part: a second step does as it opens, and gives it back as it goes; a paragraph, the words of an ask and a trace do where the page says that they are `broughtIn`. What a state of the check opens was brought in by nobody, and takes no focus, whose ring no signed board draws.
- **A press whose next step no signed board draws opens nothing.** So does an act that cannot be undone and has no board for its second step, as Restart: the port keeps the act, and the page calls it nowhere. The hand-over of the change names it, and the maintainer signs a board first.
- **An address opens the page at a thing and does nothing to it.** An open ask of a piece has one, which `askAt` of [`addresses.ts`](../../ui/app/src/shell/addresses.ts) makes for whoever writes it in a sentence: the page's own, with the ask in the fragment. The page then shows that ask with the focus on its words, and not on an answer: nothing is sent, no key is taken, and the answer is a press. An ask that is settled, and a name that no ask has, open the page as ever.
- **One thing no page does yet, and each change that builds a page says so.** Nothing is read again after an act: the page shows the port that it was given until whoever mounts it reads anew, so an act that is done gives its presses back where DS-KIT-007 asks that it say confirmed, and no adapter gives `readAgain`, the press that a refusal offers.
- **A part that the kit lacks enters the kit first,** held to the markup of a signed board that draws it. A page writes no `k-` class, and may write the names that lay it out, as `row` and `col`: the kit's `layout.css` and the app's hold them.

## The states, and the check

1. Write `invented.ts` from the boards, word for word, with the boards' own made-up names.
2. Give each state in `states.tsx` its name, `<the page's folder>/<state>`, and its board: the board's file under [`canvases/screens/`](../../ui/design-system/canvases/screens/sign-off.md), less its width and what follows. The check finds the widths that the board was signed at, and whether it was signed in dark too. Where the board draws what a press opens, the state gives the page what it holds at first, as [Overview's `unfolded`](../../ui/app/src/pages/overview/states.tsx) does. A board of which the page draws something otherwise is no state: a test holds the rest of it by its markup, and the list of the states says so.
3. Hold the page to each board by its markup, in a test that needs no browser, with `boardAt` and `pageAs` of [`markup.ts`](../../ui/app/tests/helpers/markup.ts), in dark too where a board was signed in it, or with `partsAt` and `partsAs` where a board was signed for one part alone, as an open menu. The test reads the board as the list of departures ([`departures.ts`](../../ui/tools/src/screens/departures.ts)) has a page draw it, and the page as it is drawn, so that a link fails where the list owes a button. It says which element or word differs, and `verify` runs it. What a test of any page draws it with, and takes its presses by, stands in [`page.tsx`](../../ui/app/tests/helpers/page.tsx) and [`presses.ts`](../../ui/app/tests/helpers/presses.ts).
4. Then run `pnpm --dir ui run screens`, which adds what markup cannot say: where each part stands, its colours, the picture, dark, and the accessibility checker. Where the picture alone differs, look first at what the board styles for itself in its own `<style>`: [`layout.css`](../../ui/packages/kit/src/layout.css) of the kit says it for the kit's parts, and [the app's](../../ui/app/src/shell/layout.css) for what stands round them.

A folder with a `states.tsx` is held, whether its page is built for a reader or not.

## The adapter

- **It reads, then gives one of three:** the port; the refusal of a call; or that what it read stands as no signed board draws, or as boards draw and no endpoint answers whole yet. It never draws the nearest state in place of the one that stands.
- **`lacking.ts` names in one type what the page needs and the adapter does not get from the server yet,** each field with what is missing: an endpoint, or the call. The adapter takes that type from its caller and the app has no value of it, so the page cannot be drawn for a reader with a hole in it. A test gives an invented one. Where the page stands without a fact or an act, the field may be nothing, and the port says so: the app gives nothing for it, and the page draws none of it, as [sign-in](../../ui/app/src/pages/sign-in/adapter/lacking.ts) does of who invited a person.
- **A change that adds an endpoint looks through each `lacking.ts` for what it gives now,** and where no adapter asks it yet, the field names the call. Held by review.
- **Each act is one command of the client's,** under a key made for it. A command that nothing answered keeps its key, and so does one whose refusal is `retryable`, since either may have been written: the reader who takes the act again does not do it twice. Any other answer ends the key. Whatever goes wrong ends as a refusal, never as a rejection.
- **A page has one sender, for as long as it lives.** Whoever mounts the page makes it, by `sender` of [`calls.ts`](../../ui/app/src/shell/calls.ts), and hands it to each reading, so that a key is kept though the page's data is read again. An adapter makes neither a sender nor a key. It tells the sender the command, the card with the revision that the page read, and every argument that it sends, since a command that differs in one of them is another, with a key of its own.
- **A kept key belongs to the card as the page read it.** An act may be written and its answer lost, and something may undo it before the reader takes it again, as a pause that somebody resumed. Under the kept key it would be answered from what the first one wrote, write nothing and be called done. So the key is remembered with the card's revision, which is not sent: read at another, the card is sent a new command, and the server judges it as it then stands. A comment is the one exception, by the revision `any`: its key is its id, and a turn at work moves the card, so that the words sent again stay one comment. Words that are sent again on purpose, after an answer that was lost, are then that comment too: **the change that first reads a page again after an act lets the key go, and empties the box, once a line shows the comment.**
- **What the server's vocabulary may add to is passed as its own word,** and what the page does not know is left out of what happened, never guessed. A value that the adapter itself names, as a card's role, is typed by the known values that the TypeScript client holds, as `KnownRole`, where its set has them: a set that a contract states in place, as an event's `kind`, has none.
- **Who someone is, the adapter says:** whether a person is the reader, by their id and never by their name, and whether words are a person's or an agent's, by the door that they came through.

## From a signed board to a link

1. The parts that the kit lacks.
2. The port, with a state's data for each signed board.
3. The page, until each board's markup is the page's and `screens` finds nothing.
4. The adapter, and `lacking.ts`.
5. Once nothing is lacking that the page cannot stand without, `page.ts` gives the page as `Built`, whose type is what lets `addressOf` of [`link.ts`](../../ui/app/src/shell/link.ts) take its address. `lacking.ts` goes with the last thing in it.

## What holds it

- `pnpm --dir ui run screens`: each state of each `states.tsx` against its boards, and that a built page has one.
- `tests/piece/` of the app: [`page.test.tsx`](../../ui/app/tests/piece/page.test.tsx), that each board's markup is the page's, or its part's, and that a refusal says the server's words where its act was taken; [`acts.test.tsx`](../../ui/app/tests/piece/acts.test.tsx), that each press is its own act of the port, and that its mark takes the place of the presses while it is sending; [`may.test.tsx`](../../ui/app/tests/piece/may.test.tsx), that an act not held is off and says why; [`asked.test.tsx`](../../ui/app/tests/piece/asked.test.tsx) and [`opened.test.ts`](../../ui/app/tests/piece/opened.test.ts), that an ask's address shows the ask and only reads; [`adapter.test.ts`](../../ui/app/tests/piece/adapter.test.ts) and [`told.test.ts`](../../ui/app/tests/piece/told.test.ts), that each fact is the server's; [`commands.test.ts`](../../ui/app/tests/piece/commands.test.ts), that each act is its own command, which keep their key, that an act on another card, question or revision never goes under a kept key, and that a comment is one comment though a turn moved the card.
- [`holding.test.ts`](../../ui/app/tests/holding.test.ts): what `take` and a step do while an act is under way and once it ended, by the hook as React runs it.
- The compiler: a kind of a closed list that the page does not draw, an adapter called without what it lacks, a link to a page that is not built, and an address with a word missing, by the examples of [`link.test.ts`](../../ui/app/tests/link.test.ts).
- [`client-bundle.test.ts`](../../ui/app/browser/client-bundle.test.ts), which `screens` runs: in the pinned browser, an answer and a refusal reach the page through the client, what a press opens takes the focus, and so does the ask that an address names, and the ground fills a window that is higher than the page.
- That a page draws from its port alone, and that what opens nothing is named: held by review.
