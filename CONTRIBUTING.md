# Contributing to Preview++ for Windows and Linux

Thank you for your interest! You are welcome to open issues and pull requests.

This repository is the Rust port of Preview++. Ideas and bugs of the **macOS app** belong in
[its own repository](https://github.com/CptChangotra/PreviewPlusPlus).

## Issues

- **Bugs:** say which version of the app and which system you use, the exact steps, what you expected and what
  happened, with a screenshot if it is visible. Please don't attach private documents.
- **Ideas:** say what you are trying to do and what gets in the way today.

## Code

1. Read [rust/ARCHITECTURE.md](rust/ARCHITECTURE.md) to see how the parts fit together, and [AGENTS.md](AGENTS.md)
   for the rules. They hold for people and for coding agents.
2. [rust/README.md](rust/README.md#working-on-the-code) says how to compile and open the app.
3. Keep one feature or fix per pull request. Use a draft while you are still working on it.

If you let an agent write code, you still own it. Decide what it should do before it starts, and read all of it
before you ask others to.

## Before a pull request is ready

- **Show it:** a screenshot or short video from before and after, for everything one can see.
- **Say what it is good for:** what was in the user's way, and how it is easier now.
- **Explain changes to the structure:** a new crate, dependency, or database migration needs a reason.
- **Test it**, in `rust/`:

```bash
cargo fmt --all --check
cargo clippy --all-targets
cargo test
cargo test -p ui -p desktop
```

You need only one of the two systems. GitHub runs everything on Linux and Windows. Say which one you have tried it on.
