What the runner of a pool asks of a cluster, for the attempts that the pool runs there.

The module `src/cluster` of the crate `runner/`, whose [hub](../../AGENTS.md) its rules join.

## Rules

- **A cluster is asked through `kube` in `src/cluster` alone, which hands on no type of its** ([why](../../../../../docs/decisions/2026-12-31-a-pools-runner-asks-a-cluster-through-kube.md)). Each call is sent once, within a longest wait, and one with no whole answer is away, but where its status, a 4xx other than 404, 408 and 429, says by itself that nothing was done, and where its handshake failed since what answered is not believed to be the cluster: nothing was sent then, and nothing is asked for twice. What breaks a connection after that leaves the cluster away. A Job is an attempt's by its labels and by the name that they give, never by its name alone. No time tells an end: a pod yet to begin runs, and so does what is not known here; and one that is not over is held, its Job gone or not. What a Secret holds is in no failure, and in no log line but the library's at `debug`, which only `FIRSTORDER_LOG` turns on. Held by MAP-006, by [`cluster.rs`](../../tests/runner/cluster.rs) and its modules, by the host's [`clustered.rs`](../../../../hosts/firstorder/tests/firstorder/launched/clustered.rs), and by review.
- **A cluster that is not believed ends its runner at the next list,** before a `claim`, with the fix that names what to look at, since a runner that cannot read its pool starts nothing, yet its calls are heard, so that the pool looks alive: one that has ended is silent, and a person is told of that. Some of its causes pass by themselves within minutes, as an authority that was replaced or a clock that is set right; the runner ends all the same, since whatever keeps it running starts it again, and a start reads both anew. A start and a removal that meet it fail as they do for any refusal. Held by [`unheard.rs`](../../tests/runner/cluster/unheard.rs) and by `clustered.rs`.
- **An attempt is a Job, and a Secret that the Job owns and that holds what it starts from; both have its one name, and the Job is made first.** So no attempt has two, and a runner that dies between them leaves no token that nobody finds, but a Job whose session never begins. The list says of that one that it runs, so it holds its card until its deadline, or until its turn is stopped. A start that cannot tell what it came to says that it started: the next list tells. Held by [`launcher.rs`](../../tests/runner/cluster/launcher.rs) and [`dying.rs`](../../tests/runner/cluster/dying.rs).
- **The Job is the one that the pool's chart admits,** made of the chart's own values: it names no user, since the image's own holds. Held by [`admitted.rs`](../../tests/runner/cluster/admitted.rs).
- **A removal takes the Job that was listed, by its uid, its pod first, and succeeds once nothing of the attempt is listed.** Those that follow a round's `claim` are asked for at once, after one list, and waited for once, and one that is refused or that lasts holds back no other. An attempt that was lost is removed alone, before the `claim`, once its return was taken. Held by `launcher.rs`, `unheard.rs`, [`waits.rs`](../../tests/runner/cluster/waits.rs) and the suite.
- **A list waits 20 seconds at the most, a start 55 and a removal 35, of one attempt or of many, so a round four minutes,** beside what the program takes. Held by `waits.rs`.
- **A person is told once, at `warn`, of what no runner mends:** a pod that no machine took in ten minutes, one whose session has not begun ten minutes after one did, an attempt's Job that has had no pod for as long, and a Job that has the pool's labels and is no attempt's. Of each but the last, the line says what to do. Each call that failed is a line too, each time, with its code. Held by `waits.rs`.

## Language

Owns:

- **unbelieved (of a cluster)**: said where what answered over TLS is not believed to be the cluster, so that it was sent nothing (`ClusterFailure::Unbelieved`). Why is the client's to say. One that is **away** may have heard the call.
- **unbegun**: said of an attempt whose session has not begun, by what of it waits (`Unbegun`): its Job is **podless**, or its pod is **untaken**, **left** or taken.
- **podless**: said of an attempt's Job that is not over and has no pod.
- **untaken**: said of an attempt's pod that no machine took yet, and whose Job is there.
- **left**: said of an attempt's pod that no machine took yet, and whose Job is gone, so that nothing ends it but a person.
