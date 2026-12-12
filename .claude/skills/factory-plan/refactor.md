# A wide refactor

Read when one mechanical change (a renamed column, a retyped shared type) breaks callers across the codebase at once, so no vertical slice can pass the gate. Sequence it as expand, migrate, contract:

1. **Expand:** one ticket adds the new form beside the old, so nothing breaks.
2. **Migrate:** the callers move over in batches sized by how far the change reaches (a module, a folder). Each batch is a ticket blocked by the expand. The gate passes after each batch, because the old form still exists.
3. **Contract:** one ticket deletes the old form, blocked by every batch.

When a batch can't pass the gate alone, keep the order, but let the batches share one branch. A last ticket, blocked by all of them, integrates and checks the whole. Only that ticket promises a passing gate.
