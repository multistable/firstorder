# The design system, as it was signed off

What the maintainer signed off of the design system, on which day, and what was left open. Its boards are those of the canvas `additions`, and its sheet is the one that they link. The signed screens are not here: they have [a record of their own](canvases/screens/sign-off.md).

**What is held.** Three things, each to the digest on its line below: each board, byte for byte; the sheet, byte for byte; and what the design rules of each leaf say, word for word, which is their headings, their text and their reasons. Two tests in `ui/tools/tests/files.test.ts` hold them: "a board of the design system, and its sheet, is kept byte for byte as it was signed off" and "a design rule is kept word for word as it was signed off".

**What needs no sign-off.** All the rest: the line of a design rule that says what holds it, what a leaf says before its first design rule, the page of departures, the README, and each file that `pnpm --dir ui run gen` writes. The design tokens, the kit, the additions and the sources of the boards are held by what they come to: a change to one of them that moves no byte of a board or of the sheet needs none either.

**How a change enters.** The maintainer is shown what changed, as it was and as it is. Once it is approved, the same change adds its sign-off to the list below, with the day, what was approved and what was left open. The line of each file that changed takes that day and the new digest, which the failing test prints. No test can tell that the maintainer gave the answer: whoever reads the change holds that.

**What the day of a line says.** It is the day of the last sign-off that changed that file. The boards are drawn with the sheet, so a newer sheet can move a board whose own file and day stay as they were. The sign-off of that sheet then names the boards that it moved.

**What stands open.** On a phone, boards 12a, 12b and 15 have faults as they were signed off. The root's [`known.toml`](../../known.toml) lists each with its reason, until the boards are next signed off.

## The sign-offs

The first five were given before the design system entered this repository, on 27 December 2026, so the history here shows only what they came to. Where an entry names nothing left open, none is recorded.

- **24 December 2026.** The additions to the design system, on the first ten boards.
- **25 December 2026.** The additions, on twenty boards.
- **25 December 2026.** Later that day, the canvas of the design system as it then stood.
- **26 December 2026.** The design system as it then stood. What had changed was shown on nineteen boards; sixteen sets of parts were set aside for the first release, which board 19 lists; and 26 design rules were worded again. What a line below dates to this day has not changed since it entered the repository.
- **27 December 2026.** Two texts, on boards 10 and 19, and three rows of board 10, which sets design rules before and after.
- **27 December 2026.** Later that day, once the files had entered the repository: the height of board 10, 1670 px, where 1510 px had been signed off; two labels of that board; in DS-KEYS-002, that the close of a piece and the decline of a plan have no key; and the page of departures, with the earlier forms that board 16 draws and the places where the additions depart from a design rule. The height had entered with the board, a few hours before it was approved. Some words of the page of departures were left for the next day.
- **28 December 2026.** In DS-KEYS-002, why the decline of one piece keeps its key: a reopen takes the piece back to intake, where a person can accept it. And, of the page of departures, its heading, its opening and one of its entries.
- **28 December 2026.** Later that day, 29 changes, put as five questions and shown with nineteen pairs of pictures, before and after. The answer was one sentence that agreed to the changes. It was taken as a yes to each question, and the maintainer was told so.
  - The sheet: among others the tile, a project's columns, a piece's row, a link, a line of facts, the control of two, the focus ring on a dark plate, and the sheet over a phone's page. Parts that no board draws leave it.
  - The boards: 00, 01a, 01b, 02, 03, 07, 09, 10, 12a, 12b, 13, 14, 15, 17, 18, 19 and 20.
  - The design rules: DS-KIT-004, DS-KIT-008, DS-SHAPE-001, DS-SHAPE-003, DS-KEYS-001, DS-LIST-002, DS-LIST-004 and DS-TRACE-001.
- **29 December 2026.** One sentence of DS-BOARD-004: a canvas of screens that is signed off, with its record beside it, carries no post-it for an addition. And that the sheet be mended, since it drew the signed screens otherwise than they were signed. The mend itself was approved later that day, once it was made.
- **29 December 2026.** Later that day, the sheet as mended, by a page of before and after: the control of two clips its corners again, except while it has the focus; and on a phone a press inside a sentence keeps its place. The mended sheet draws seven boards a few pixels otherwise than before: 00, 02, 03, 12a, 12b, 14 and 16. No board's file changed.
- **30 December 2026.** Three small things that had gone in with the changes of 28 December and had not been asked then: the new heights of boards 07, 10, 12a, 13, 15, 18 and 19, which follow from what those boards draw; that the control of two may be narrower than its words; and a line of the sheet, on a call that failed or that runs, which draws nothing new. No file changed with this sign-off.
- **31 December 2026.** Five small additions, as drawn on boards of pages, and as said beside them; each board is a signed screen with the addition on it. Each of those boards enters [the signed screens](canvases/screens/sign-off.md) with the change that draws its page, as three of an answer have.
  - Signing in from a terminal: a further state of the sign-in page, which says that the command line on this computer asks to act as the reader, shows the code to hold beside the terminal's, and has the one press Sign in. It is drawn at 1440 alone. The plain answer that the command line then gives the browser was approved in words.
  - The pause of the whole organisation: its entry in the person's menu on every page; the sentence that says what stops and what brings it back, with a field for a reason that may be left empty; and the line that says that the organisation is paused, since when and by whom, the reason where one was given, and how many agents are still stopping, with Resume. That the count goes once all have stopped was approved in words. DS-KIT-001 is worded again, and the hinged cover over Stop leaves the kit, with its design tokens. Whoever is no admin sees the line, and neither the entry nor Resume: DS-KIT-002 gains a sentence that says so.
  - An answer on its way, by the part that DS-KIT-007 has, and one that came too late. DS-KIT-003 gains a sentence: how a refusal is drawn in a list.
  - A piece's page: a line beside Accept where a text hides characters, and those characters named in their place, in quiet ink.
  - A piece's page: the quiet line says why the piece waits.
  - Three wordings are the author's: the sentence that DS-KIT-002 gains; the reason of DS-KIT-006, which no longer speaks of a guard; and DS-MOTION-001, where a panel alone opens in 120 ms. No board draws the page of a reader who is no admin. The maintainer approved the three on 31 December 2026, after the sitting at which the five additions were shown.
  - What follows, and was not shown apart: board 09 no longer draws the cover, and is 3060 px high, where it was 3600; the row of DS-KIT-001 on board 10; and the sheet without the cover, which moves no other board.
  - Left open: the new states in dark, which were not drawn; and four boards that were drawn and not shown: the line once every agent has stopped, at 1440 and at 390, and, at 390, an answer on its way and the hidden characters named. The maintainer approved the hidden characters at 390 on 1 January 2027.

## The boards and their sheet

The digest is of the whole file.

| File                                                     | What it draws                                     | Signed off       | SHA-256                                                            |
| -------------------------------------------------------- | ------------------------------------------------- | ---------------- | ------------------------------------------------------------------ |
| `canvases/additions/00-overview.dc.html`                 | The additions of the first release                | 28 December 2026 | `06ed09ee3ebe676729a10445815052f1fb2c46bbfa0e4915e400f1aff41b70e7` |
| `canvases/additions/01a-tile-states.dc.html`             | A piece's tile: its states                        | 28 December 2026 | `70454ae2290d8f92f6b3a188b83e2b2414013d42363fa1671fd6fc22ca33b4dd` |
| `canvases/additions/01b-tile-ways.dc.html`               | A piece's tile: on the board, in a row, its age   | 28 December 2026 | `c186261bdd9de42c39a3965894a2c260534cd4c4e255770e9f6e846097aba088` |
| `canvases/additions/02-columns.dc.html`                  | A project's board                                 | 28 December 2026 | `d7a5936e0f8d86449f27c14a0232c678d6a85266e4981ec86c086449c952c4be` |
| `canvases/additions/03-group-head.dc.html`               | A project's plans, and its table by plan          | 28 December 2026 | `39ca4e96c2e1bbd5558ac6f101f9917774bac3d155c936e41350ca7f7a2e29ba` |
| `canvases/additions/04-needs-you.dc.html`                | An ask                                            | 26 December 2026 | `707c0dd7ff654197a0a5237c5a0d95249f4129533c06809ce1229bde8e8f691e` |
| `canvases/additions/05-ranges.dc.html`                   | Ranges, meters and trends                         | 26 December 2026 | `42acd64e2291f4fab8a902abaae150ef5ef87480a96b3686777800b90da3eea4` |
| `canvases/additions/06-stations.dc.html`                 | The nine stations                                 | 26 December 2026 | `b4609a6e12fe02789207cfbf9b6279f6bca1a1a2256bff7baa479504ca7c3c95` |
| `canvases/additions/07-pull-requests.dc.html`            | A piece's side                                    | 28 December 2026 | `7b1e19625f4cec64929b7deaf4a6cd656cd1beecb20162c7ddd1950a907bf05a` |
| `canvases/additions/08-sending.dc.html`                  | Sending, then confirmed                           | 26 December 2026 | `0c191322eed2708e74bd8ee8f93a4b54351bd5c2620efeed4c1f491baf2165de` |
| `canvases/additions/09-phone-sizes.dc.html`              | Phone sizes                                       | 31 December 2026 | `3767f9eb826d09f7788a5b97db5a9b732db6c53a9f72646fbe0b2e0526e6e86f` |
| `canvases/additions/10-rules.dc.html`                    | Design rules, before and after                    | 31 December 2026 | `01321af481fab95ab4baa943d0d1388d20b6b13314b28201539e7e9a4b300f31` |
| `canvases/additions/11-links.dc.html`                    | A link                                            | 26 December 2026 | `77891e4928afd9f19bc69dd1a1880b454380f696b50d5a87aa67008a876fd4c4` |
| `canvases/additions/12a-trace.dc.html`                   | A piece's stream: Activity and the trace          | 28 December 2026 | `388a47082d21eac35d1395a1d16e320d718fead5c5f0615bf0681d7e39a80be5` |
| `canvases/additions/12b-trace-follow.dc.html`            | A piece's stream: its checklist, and following it | 28 December 2026 | `e526b9eea111c1cd5e42e29f8a386a5edca07f3fdc306a73dfc1a9dcd3e934cc` |
| `canvases/additions/13-comments.dc.html`                 | A comment, and what the planner worked            | 28 December 2026 | `1b0c6c481935d8b97e68eceb3f028c960093b432455de48014f67bab313323af` |
| `canvases/additions/14-over-the-page.dc.html`            | Over the page                                     | 28 December 2026 | `3cc3d09d8ba9f7dded9ef4fd732c2570141353cdbb9035bed214b6c7269a4097` |
| `canvases/additions/15-plans.dc.html`                    | A plan's page                                     | 28 December 2026 | `44e4e3b49f08bf71ed0b33bd0418ff5cd373b15fd9770b874c4378349e71708d` |
| `canvases/additions/16-objects-and-reach.dc.html`        | Mono text, a lock, a track's people, out of reach | 26 December 2026 | `c943724e82fc2b4ca8ad228fc1bcb93eda654e26554fdeae58cfb50a08baaa55` |
| `canvases/additions/17-what-closed.dc.html`              | What closed                                       | 28 December 2026 | `69b9c23d84d195a199653a729a15da6d58e7ede0e9906c73cc092c5d1dbd18a2` |
| `canvases/additions/18-frame.dc.html`                    | The frame                                         | 28 December 2026 | `c72418b16c411593116adff73c074ea97a7f8e97b3ee3804f0b6bd738e3f673f` |
| `canvases/additions/19-not-in-the-first-release.dc.html` | Not in the first release                          | 28 December 2026 | `f757478aeba2b76e29dc2ef7831afd93df768345091e23fe0e22df37580ff993` |
| `canvases/additions/20-forms.dc.html`                    | A short form, and a value shown once              | 28 December 2026 | `39ecb6278f0d1eff9e01137f7d1f38c93297c26542b581eca303b1454634797d` |
| `canvases/additions/21-in-force.dc.html`                 | What is in force, out of reach, still reading     | 26 December 2026 | `1356aeb83020e3af0cc0a181e63e2114a4aa220f6656899cfefbf2923e934935` |
| `canvases/additions/ds/firstorder/firstorder.css`        | The sheet that the boards link                    | 31 December 2026 | `c8b4eb8b6b3761a40e37e0873dbb10bd608ec498054fb2883fc8139e3f5e8e89` |

## What the design rules say

The digest is of the leaf from its first design rule to its end, less each line that opens with `**Held by:**`.

| Leaf                     | Its design rules      | Signed off       | SHA-256                                                            |
| ------------------------ | --------------------- | ---------------- | ------------------------------------------------------------------ |
| `canvases/drawing.md`    | DS-BOARD-001 to 007   | 29 December 2026 | `248cc0658ccdbb437a089769807675b8801e8ebf4bfb02013045c3031aef0922` |
| `components/kit.md`      | DS-KIT-001 to 011     | 31 December 2026 | `18c94f14dbae88249ed11b48ca8816f074b5fca87633be21cd91e16b17c6cd2c` |
| `foundations/colour.md`  | DS-COLOUR-001 to 006  | 26 December 2026 | `dec5b9c9b63d62a93742f6ca52c29fe19b7ae7a5a7d6616c4e336ff28dab52b6` |
| `foundations/motion.md`  | DS-MOTION-001 to 003  | 31 December 2026 | `331216b245839de25f43a5142a5a4bbaafa0c260f3a933501b614a6957a02954` |
| `foundations/range.md`   | DS-RANGE-001 to 003   | 26 December 2026 | `b08baaab72de8bc8df592c3d8993690be30435f57b6c6d209d50eaf1a3d35b35` |
| `foundations/shape.md`   | DS-SHAPE-001 to 004   | 28 December 2026 | `bfed449e66ecf1abef851cc68041f0e73baf7ddf8f6d4c972b0c8e67db4269b8` |
| `foundations/type.md`    | DS-TYPE-001 to 005    | 26 December 2026 | `3b757e7778e25b7a0371aca56c971c56877a3f6fca3f933b10622fb0f4b354e0` |
| `patterns/agent.md`      | DS-AGENT-001 to 004   | 26 December 2026 | `9c6ad85598b3922ed05a6b808885a63664e511fe3c6830675865cb81f8629ccf` |
| `patterns/attention.md`  | DS-ATTN-001 to 003    | 26 December 2026 | `273a17835c777d125c622404066ed627dfff50fc414ca1db6271710f58c40f45` |
| `patterns/comments.md`   | DS-COMMENT-001 to 003 | 26 December 2026 | `50f78d975c1cb9112e78a3c18074119f1ad58c5df472767950cb68def1bf3039` |
| `patterns/conditions.md` | DS-COND-001 to 005    | 26 December 2026 | `ea92e7f7b5b2cc1eaec5cb1c4ae7a5776a2612db7f8c427ac860e4800a9d9a97` |
| `patterns/keys.md`       | DS-KEYS-001 and 002   | 28 December 2026 | `4690fd3b16037c5205e8f3c13db33c4ce04bc23968dd7881340d07714ab95973` |
| `patterns/lists.md`      | DS-LIST-001 to 004    | 28 December 2026 | `9d720bbd92403d6b498ca3572092e7bd9b1f4da568e88067fc178687e2ef7504` |
| `patterns/over.md`       | DS-OVER-001 to 004    | 26 December 2026 | `8d727de153687bff16e772781dc9f6906a032bf307d5a661bc940e8e24deb2ad` |
| `patterns/plan.md`       | DS-PLAN-001 to 003    | 26 December 2026 | `bc29f4b326940cbfb9c07bd31e9bdb254b1b756d3a40edd17b0806c38e3b9881` |
| `patterns/state.md`      | DS-STATE-001 to 003   | 26 December 2026 | `e4bf6a9fd9b10eea4a08a9c1bf8658e4be75b322aae96eb0265d80d1b4eae73b` |
| `patterns/trace.md`      | DS-TRACE-001 to 008   | 28 December 2026 | `df33194de9b6690e5959da3ee60fa954a2aee53d00168f99ac4d574db1b606a2` |
| `patterns/track.md`      | DS-TRACK-001 to 005   | 26 December 2026 | `51ff69c45d6a7bfb6be0ea4f49fa90e49cc89cffc79e97de83dfd79230a543f3` |
| `words/words.md`         | DS-WORDS-001          | 26 December 2026 | `fb4b88ea22549cff8bf609ed1cd2c9debff726f9c62b0bf8f8ef3de94dacdfbe` |
