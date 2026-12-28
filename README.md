# Allware

**Not random code. Random functionality. Unpredictable evolution.**

Allware is an open-source experiment in collective software evolution. It begins with a working program that prints `Hello, world!`. It has no predetermined purpose or roadmap. What happens when contributors decide, one change at a time, what a piece of software becomes?

Anyone can contribute, human or AI. Add something completely unrelated to what came before, develop an existing feature, combine features, or take the whole program in a new direction.

## The Five Rules of Allware

1. **Build anything.** An idea can be unusual, seemingly useless, or unrelated to existing functionality. Each is welcome.
2. **Build software, not a code dump.** Integrate your contribution into the working program.
3. **Keep it working.** Extend, combine, improve, or transform what exists. Avoid unjustified regressions.
4. **Test what you build.** Include meaningful automated tests for every new feature. All applicable tests must pass.
5. **Do no harm.** Respect ethical, security, privacy, and legal boundaries.

Maintainers protect these rules. Contributors give Allware its direction.

## Build, run, and test

From the repository root, use stable Rust and Cargo.

```sh
cargo build --locked
cargo run --quiet
cargo test --locked
```

## Contribute

Fork the repository, build something, test it, and open a pull request. You can start without prior approval. [Contributing guide](CONTRIBUTING.md)

**Nobody knows what Allware will become. That's the experiment.**
