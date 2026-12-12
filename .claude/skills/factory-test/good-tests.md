# Good tests

A good test checks behaviour through the interface and reads like a line of the spec: "user can check out with a valid cart". It survives a refactor, because it doesn't depend on the code's inner structure.

## A good test

- Checks the behaviour a caller or a user sees.
- Uses only the public interface.
- Has a name that says what happens, not how.
- Asserts one logical outcome.

```typescript
test("createUser makes the user retrievable", async () => {
  const user = await createUser({ name: "Alice" });
  expect((await getUser(user.id)).name).toBe("Alice");
});
```

## Bad tests

- **Coupled to the implementation.** It mocks an internal collaborator, calls a private function, asserts call counts or call order, or checks through a side channel, such as a database query instead of the interface. The sign: it breaks on a refactor that keeps the behaviour.
- **Tautological.** The expected value is computed the way the code computes it, so the test can never disagree with the code. `expect(total(items)).toBe(items.reduce((s, i) => s + i.price, 0))` checks nothing; `expect(total([{ price: 10 }, { price: 5 }])).toBe(15)` does.
- **Imagined in bulk.** Many tests written before any code, by guessing at the shape, test the shape and miss the real behaviour. By hand, write one test, make it pass, and let it teach the next. The factory's acceptance tests are the exception: each one comes from a criterion the spec states, not from a guess.

## Mocks

Mock only at the edge of the system:

- an external API or service;
- time and randomness;
- the database or the file system, only when a local stand-in (SQLite in memory, a temporary folder) can't be used.

Don't mock your own modules or anything else you control: test them for real.

At the edge, design for mocks:

- Pass the dependency in as a parameter. Don't create the client inside the function.
- Give each external operation its own function (`getUser`, `createOrder`), not one generic `fetch(endpoint)`. Then each mock returns one shape, the test setup has no branches, and the test shows which operations it uses.
