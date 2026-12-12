# Designing a module

Read this when the task creates a module or changes a module's interface. A module the task doesn't need to change stays as it is (`SKILL.md` step 3).

## Words

Use these words with these meanings. Say "seam" or "interface", not "boundary", "API" or "component".

- **Module:** anything with an interface and an implementation, at any scale: a function, a type, a Rust module, a Svelte component, a slice across the Rust and TypeScript sides.
- **Interface:** everything a caller must know to use the module correctly: the signature, and also the invariants, the order of calls, the error modes, the configuration it needs and its performance. It is more than the TypeScript `interface` keyword or a type's public methods.
- **Implementation:** the code inside the module.
- **Depth:** how much behaviour a caller or a test gets for each part of the interface it must learn. A module is **deep** when a small interface hides much behaviour, and **shallow** when the interface is almost as large as the implementation. Depth is measured at the interface, not as a ratio of lines: a ratio rewards padding the implementation.
- **Seam:** the place where the module's interface lives, where you can change behaviour without editing that place. Where the seam goes is a separate decision from what goes behind it.
- **Adapter:** a concrete thing that fills the interface at a seam. The word names its role, not its size.
- **Leverage:** what callers get from depth: one implementation serves every call site and every test.
- **Locality:** what maintainers get from depth: a change, a bug and its fix stay in one place.

## Rules

- **Make the interface small.** Ask: can it have fewer functions, simpler parameters, more hidden inside?
- **Depth belongs to the interface.** A deep module can have small internal parts and **internal seams** that its own tests use. Don't expose an internal seam through the interface because a test uses it.
- **Apply the deletion test.** Imagine the module deleted. When the complexity vanishes, the module only passed calls through: remove it. When the complexity comes back in every caller, keep it.
- **The interface is the test surface.** Callers and tests cross the same seam. A test that needs to reach past the interface shows the module has the wrong shape.
- **Two adapters make a real seam.** Add a seam only when two adapters need it, usually production and test. A seam with one adapter is indirection.
- **Write for testing:** take dependencies as parameters instead of creating them inside, return results instead of changing state on the side, and keep the surface small.

## Dependencies across the seam

Classify each dependency of the module. The class decides how its tests cross the seam.

| Class | Example | How to test |
|---|---|---|
| In process | pure computation, in-memory state | Test through the interface directly. No adapter. |
| Local stand-in | SQLite in memory, a temporary folder | Run the stand-in in the test. The seam stays internal. |
| Remote, ours | a service of ours over the network | Define a port at the seam: a production adapter and an in-memory adapter for tests. |
| Remote, not ours | a third-party API | Take it as an injected port; tests use a mock adapter. |

When tests at the new interface exist, delete the old tests of the shallow modules it replaced. A test that must change when the implementation changes tests past the interface.

## Design it twice

When the person asks for alternatives, or the interface will be hard to change later, design it more than once. The first design is seldom the best.

1. Write the problem for the person: the constraints any interface must meet, the dependencies and their class, and a rough code sketch that makes the constraints concrete. Go on to step 2 at once.
2. Start three or more subagents in parallel. Give each the file paths, the coupling, the dependency classes, the words above and `GLOSSARY.md`'s words, and one constraint: the smallest interface (one to three entry points); the most flexible; the simplest common call; ports and adapters for the dependencies across the seam. Each returns the interface with its invariants and error modes, a usage example, what it hides, its adapters, and where its leverage is high or thin.
3. Show each design, then compare them by depth, locality and seam placement. Recommend one, or a mix of two, and say why.
