# An attempt on a machine is supervised by the program itself, run again in that role, and by no shell

Status: accepted

## Context

[`2026-12-23-one-forge-and-one-cloud-behind-ports.md`](2026-12-23-one-forge-and-one-cloud-behind-ports.md) decides that a turn is started by one launcher, behind which stand a Kubernetes Job and a child process. It does not say what stands between the launcher and that child.

- **Something must outlive the runner.** A runner that starts again has to learn how each attempt that it finds ended. A machine tells how a process ended to the process that started it, and to no other. So what waits for an attempt's program cannot be the runner alone.
- **An attempt is more than one process.** Its program starts others, and a removal is to return only once none of them runs. A machine ends them together where they stand in one group of processes.
- **A process's number says nothing for long.** The machine gives it to another process once the first is gone. A launcher that wrote a number down, and signalled it after a restart, could end a stranger.
- **What waits for an attempt must stand outside it.** A program may signal its whole group, and a machine stops a whole group of processes when one of them reads a terminal that it is not in front of. Whatever watches over an attempt from inside its group is signalled and stopped with it. And a signal that reaches the runner's own group, as a terminal sends one, must not end its attempts.
- **SEC-001 refuses a shell,** since a shell reads what it is given as a program.

## Decision

- **The first process of an attempt is the program itself, run again as the attempt's supervisor.** It starts the attempt's program, waits for it, writes down how it ended, and ends whatever is left of its group. No shell stands between them, and SEC-001 has no exception for it.
- **The supervisor leads a session of its own, and the attempt's program leads a group of processes of its own inside it.** So the attempt has no terminal, a signal that the program sends to its whole group does not reach the supervisor, a signal that reaches the runner's group reaches neither of them, and the group is ended from outside it.
- **The launcher signals no attempt, and takes no process's number from any file.** It asks the supervisor by a word, and there are two: one asks the group to end, and one ends it. The supervisor signals only the group that it started itself, and only while it has not yet collected the program that leads it: until then the group's number cannot have passed to another. Any other text asks for nothing. The one process that the launcher ends itself is a supervisor that it has just started and not yet collected, where that supervisor did not say in time that the program began.
- **How the program ended is written in one step, and says which it was:** a status that it exited with, or the signal that ended it.
- **A start succeeds once the supervisor says that the attempt's program has begun, and fails only where nothing of the attempt is seen to run:** a start that brought no answer is undone by the word that a removal sends, and where something of it runs even then, or that cannot be told, the start does not fail. The attempt is then held, and the launcher says of it what its folder shows: that it runs, also where the folder cannot be read, or how it ended, and that it is lost where nothing there says how. The supervisor finds the program's file itself and starts it by the machine's plain call, which searches no path and hands no file to a shell. Where the machine refuses to run it, the start fails with the machine's own reason.
- **The role is no command.** It is in no listing, and no command's words reach it: the program takes the role from the name that it is started under, which the launcher sets. The host tells the launcher which file to run in that role, by its whole path, and the launcher looks for none.
- **What an attempt's program can write is checked for its form, and for no more.** A file that does not read as what the supervisor writes is read as no word of how the attempt ended. It costs that attempt its status, and the pool nothing.

## Alternatives

- **A shell of a few lines in the same role,** every word of it a constant and each value an argument of its own. Refused, and it was the closest. It is less code, and it needs no library. But it has to be right under every shell that a machine calls `sh`, which differ in job control, and which the program neither ships nor pins. The standard gives a script no command that starts a session, so it can stand outside the group that it watches only by job control. A script learns that a program has ended only by collecting it, and from then on the group's number may be another's: it cannot end what is left of a group and be sure whose group it signals. It cannot tell a signal from an exit with the same number. It runs on no machine without a shell. And it is an exception to a rule that is simplest to keep with none.
- **A second program of our own, beside the first.** Refused: what is shipped is one program, and a second one could be missing, or of another release than the launcher that starts it.
- **A supervisor from outside,** one of the small programs that lead a session and wait. Refused: each person's machine would need it installed, or the program would have to fetch, check and carry one for each platform.
- **A command of the command line.** Refused: a command answers whoever types it with one line and an exit status, and this role answers nobody.
- **The runner as the only one that waits.** Refused: a runner that starts again would find an attempt that ended, and could never say how.
- **The process's number in a file.** Refused: after a restart the number may be another process's.

## Consequences

- The program can be started in two ways, and whoever reads its `main` has to know of the second. It is told apart there before anything else is read.
- What is shipped names a library for signals and sessions, since the workspace forbids `unsafe` code.
- Each attempt runs the whole program once more, as its supervisor, for as long as the attempt lasts.
- The supervisor outlives the runner only where the host lets it. A service manager that ends every process of the runner's unit when the runner stops ends the supervisors too, and a container ends them with itself. An attempt whose supervisor was ended so leaves no word of how it ended, and is lost as crashed.
- An attempt can outlive the release that started it. A launcher of a later release meets a supervisor of an earlier one, so the words and the files between the two change only so that each still reads the other.
- On a machine whose program was replaced while its runner ran, the file at the program's path may be another release, or gone. The start then fails, or starts a supervisor that still has to read the launcher's words.
- A process that leaves the group is not ended with it. While it holds the attempt's output, the removal fails and says so; once it has closed that too, nothing sees it, and a removal returns while it runs. A program that ends its supervisor on purpose runs on with nothing watching it, and can leave a false word of how it ended: an attempt's program has the runner's own rights, and nothing here keeps it from either.
- Held by SEC-001, for a shell; by review, for a second place that sends a signal or a role that becomes a command. The rule's home is the hub of the runner, [`crates/cli/runner/AGENTS.md`](../../crates/cli/runner/AGENTS.md).
