# What a script wrote is read by its script, its lists and a comparison

Status: accepted

## Context

- **What a change owes.** Every change is read whole by someone who wrote none of it, and a change to a held path is read whole by two such readers: [`REVIEW.md`](../../REVIEW.md#the-record-of-a-review). It said nothing of a change that a script writes.
- **Such a change can be too large to be read whole honestly.** One that changes a word everywhere is thousands of lines that say one thing. A reader of those tires, and misses faults.
- **The script, its lists and a comparison decide every line of it.** The script says how a line changes, its lists say where and in what words, and a comparison shows that nothing else was written.
- **It narrows [`2026-12-22-two-reads-for-what-judges-a-change-and-one-elsewhere.md`](2026-12-22-two-reads-for-what-judges-a-change-and-one-elsewhere.md),** which says that what a held path owes is as it was, two reads. The number of readers stays. This record says what a read is, for the lines that a script wrote.
- **It narrows [`2026-12-20-the-merge-that-judges-a-record-is-gits-own.md`](2026-12-20-the-merge-that-judges-a-record-is-gits-own.md) too,** which says that a held path owes two comments from two readers, each of whom read the change whole. For the lines that a script wrote, what each of them read is the script and its lists.

## Decision

What a script wrote, in a change that keeps it in a commit of its own, apart from the rest: two things count as its read. Each reader that the change owes reads the script and its lists whole, as they stand in this repository. And a machine's comparison of that commit with a fresh run of the script on the commit before it finds no difference. Nobody reads the lines that the script wrote one by one. Where the script or one of its lists changes after that read, each reader reads what changed whole, and the comparison is run again; a read of the rest stands. A file that a generator writes is made again and compared by a machine, and nobody reads it. What was changed by hand is read whole, as in any change, by each reader that the change owes.

## Alternatives

- **Every line read whole, by each reader.** Refused: no rule would change, but tired readers miss faults, and the change waits longer.

## Consequences

- **A fault in the script, or in a default of a list, can be a fault at many lines at once.** So each reader's time goes there, and to what was changed by hand.
- **A word of a list that is wrong and reads well is found by a reader of the list, or by nobody.** The comparison shows that the script wrote the lines, and not that they are true.
- Held by review: no check reads who ran the comparison. Its home is [`REVIEW.md`](../../REVIEW.md#the-record-of-a-review).
