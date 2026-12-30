# The signed screens of a piece's page

A canvas of screens, not of the design system: a piece's page in the seven states where no agent is at work, at 1440 and at 390 px, in light. _Taken over_ was drawn at 1440 alone, and no state in dark. A built page is held to these boards by `pnpm --dir ui run screens`.

**Kept byte for byte.** Each file is the one that was signed off, and nothing in this repository draws it again: no program writes one, and a board is never mended here. A page that cannot be built as its board draws it goes back to the maintainer with both pictures, and a changed board enters with its own sign-off and its own line below. The test "a signed screen is kept byte for byte" in `ui/tools/tests/screens/signed.test.ts` holds each file to its digest.

**What the sign-off covered.** The boards of _a question for you_ were approved on 25 December 2026, among the 78 boards of the simplified core. The others were approved on 26 December 2026, with the 77 boards of the states then owed, and that approval left the 78 as they were. They are drawn with the sheet beside them, which is a little older than the design system's own. So they name parts of the design system's additions, and carry no post-it for them: what they draw was approved as a screen.

**Two parts alone.** The four boards of _More, open_ and of _Close, its second step_ show an agent at work, a state that no page is held to yet. They are here for the menu and for the second step, and for nothing else on them.

**What it left open.** A piece that has stopped reads much the same, whatever stopped it. That was said when they were approved, and not settled: they stay as drawn. A piece's page may be linked without its tab _Trace_ and its entry _Restart_ until the commands behind them exist, by an approval of 27 December 2026.

**The sheet, signed again.** On 29 December 2026 the maintainer was asked to accept the seventeen screens as the design system's sheet of that day draws them. Thirteen are the same picture as when they were signed. Four differ by one pixel, by 3 of 255 in each channel: paused, taken over, quarantined and answered, each at 1440 px. The older sheet cut the faint left edge of the first letter of an event's line, and the newer one draws it. The maintainer was shown each of the four as it was signed and as it is drawn now. The answer was "Approved". It covers the seventeen screens as the newer sheet draws them, and this canvas's copy of the sheet: the newer one stands in the place of the older, which is the one spoken of above, and its line below carries that day and its digest. It left nothing open of the boards' markup, which does not change. A later change of the design system's sheet that moves a signed screen is shown to the maintainer before it lands.

## The files

| File                                        | What it draws                                | Signed off, 2026 | What a built page is held to | SHA-256                                                            |
| ------------------------------------------- | -------------------------------------------- | ---------------- | ---------------------------- | ------------------------------------------------------------------ |
| `piece-16-question-1440-light.dc.html`      | A question for you                           | 25 December      | the whole page               | `a70e890f9595e34cb987da1130139688215b604f424ad8dc519e6e13a0b6ad26` |
| `piece-16-question-390-light.dc.html`       | A question for you                           | 25 December      | the whole page               | `0e92bcf0d21e17e75774302d1685d2208c101ca8921eb6bde03fd47521a01fed` |
| `piece-24-waiting-1440-light.dc.html`       | Waiting                                      | 26 December      | the whole page               | `d2d8d4fa5a7c3fecdee4de7245f3f1464fdaf1eeef87edc3ba7817d78547c083` |
| `piece-24-waiting-390-light.dc.html`        | Waiting                                      | 26 December      | the whole page               | `db9e281cb8be7cb167bbb80dfb341318df524ba951eed18bb3744d16435e03c3` |
| `piece-26-brief-1440-light.dc.html`         | The brief whole, waiting for your acceptance | 26 December      | the whole page               | `2c3bc7a7a1b5a6c4c0190ede78086677f50bbe0ada8fef6047a9b0eb1468f39a` |
| `piece-26-brief-390-light.dc.html`          | The brief whole, waiting for your acceptance | 26 December      | the whole page               | `705f061b37ced3e68f09386c40c646a31314f0e3ed444648b2d392f72f556c60` |
| `piece-30-paused-1440-light.dc.html`        | Paused by you                                | 26 December      | the whole page               | `b33da41b0b8b25731ae6c1d3dc164c4b7d73eedb801f41c46fd661543c60f0e3` |
| `piece-30-paused-390-light.dc.html`         | Paused by you                                | 26 December      | the whole page               | `05dc3e8a49aba14ce6a30516dc47cb05f9d6793006d4c06a9e3249c1a8a4a73b` |
| `piece-32-taken-over-1440-light.dc.html`    | Taken over by you                            | 26 December      | the whole page               | `dcf768243ea8f0be0045a3a79c942e7c40ba680943c96675337a4ea66f570310` |
| `piece-34-quarantined-1440-light.dc.html`   | Stopped by the platform                      | 26 December      | the whole page               | `91bed7d2e5a16c149dafe92c9d1d38898dde154b76283d83f70352859a343bad` |
| `piece-34-quarantined-390-light.dc.html`    | Stopped by the platform                      | 26 December      | the whole page               | `3d712eaee46d016e1d2c72fcd3b62113bd445cc874453a8d5124a7ffe5f78a75` |
| `piece-36-answered-1440-light.dc.html`      | Answered                                     | 26 December      | the whole page               | `a19eabe6b42c66e003d508694fe99a8b0ea872893bff1a8dbf86c48f1e3da63e` |
| `piece-36-answered-390-light.dc.html`       | Answered                                     | 26 December      | the whole page               | `9ec5a176cbb3324fa73a89bbf81750c7961f453043b09148adb5172340cfaf68` |
| `piece-40-more-open-1440-light.dc.html`     | More, open                                   | 26 December      | its menu alone               | `54a4fa07b0bfa3fe8124d7158d58de80ca0abe1fcee5883bbb40300e12829d7c` |
| `piece-40-more-open-390-light.dc.html`      | More, open                                   | 26 December      | its menu alone               | `cff75668c5f1a60996d137174453ca123cbd709f6ecfc7c509142c48fe4bf629` |
| `piece-42-close-confirm-1440-light.dc.html` | Close, its second step                       | 26 December      | its second step alone        | `43300d51a8524a2d18dbba526a4d8e109831479011c9f15d3c50276151425634` |
| `piece-42-close-confirm-390-light.dc.html`  | Close, its second step                       | 26 December      | its second step alone        | `211be573bb6db8f1cd7deb920cec8e4af69414f642e9322b8a48f4ead656964c` |
| `ds/firstorder/firstorder.css`              | the sheet that the boards link               | 29 December      | the boards' drawing          | `27506f1af4d55b430f49e62556f78af3d8afafc47861e8a392a22c7aad59cf34` |
