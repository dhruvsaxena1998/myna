Newer in the local tracker copy:

> **Changed while building (PR #253):** decision 8's FTS5 table and triggers can't pass `migrations_only_add` (a trigger holds `UPDATE `). The index is built in memory by the reader instead, only from lines that aren't left out, and rebuilt when `PRAGMA data_version` or the connection's own changes move. There's no migration.
