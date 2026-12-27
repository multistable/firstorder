Helpers that decide nothing and know no part of the program. Each crate does one thing.

The row `utils`: `pg/`, the plumbing of Postgres, in the package `firstorder-pg`, `objects/`, a store of objects, in the package `firstorder-objects`, `aws/`, what the program asks of AWS, in the package `firstorder-aws`, `postgres-server/`, a Postgres server on a person's own machine, in the package `firstorder-postgres-server`, and `sandbox/`, a program confined by the operating system, in the package `firstorder-sandbox`, each with a hub of its own, which states the rules, the words and the commands that it has, and joins the row's.

## Rules

- **A crate of the row imports nothing of the workspace,** so that any row may use it and it changes for no part's reason: the row's `may_import` in [`crates/map.toml`](../map.toml) is empty. Held by MAP-001.

## Map

<!-- begin generated map -->
- [`aws/`](aws/AGENTS.md): what the program asks of AWS, through its SDK, which decides nothing and knows no part of the program: a database's login token, signed for a login with the credentials and at the time that its caller gives; a key's signature of a digest by the key service, as the service gives it and in the fixed form that a JSON web token signed with ES256 carries, and the key's public key; and the chain that finds a workload's credentials.
- [`objects/`](objects/AGENTS.md): A store of objects, each by its key, which decides nothing and knows no part of the program: put, which overwrites or creates only where the key is absent; get; head; list, in the order of the keys; and delete; in memory and in a folder of the machine's, with an empty folder for each test.
- [`pg/`](pg/AGENTS.md): the plumbing of Postgres, which decides nothing and knows no part of the program: a database and its address, bound to no key or to one, its transactions with the order of their steps and their one time, how long a connection waits, the failures that a caller tells apart and the one reading of a failure as a store's, the run of a context's migrations under a history of its own, told the names of the roles that the caller keys, and the reading of whether a history fits them, the catalogue check of the roles that a row rule binds and of the tables that it keeps apart, and an empty database for each test, taken as the database role that the test names.
- [`postgres-server/`](postgres-server/AGENTS.md): A Postgres server on a person's own machine, which decides nothing and knows no part of the program.
- [`sandbox/`](sandbox/AGENTS.md): A program confined by the operating system's own sandbox, in a crate that decides nothing and knows no part of the program.
<!-- end generated map -->
