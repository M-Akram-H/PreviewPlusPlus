# AGENTS.md — Engineering Guide

This repository is **Preview++ for Windows and Linux**: a PDF annotator, Markdown/LaTeX workspace, EPUB
reader, image viewer and code editor with a terminal, and the command `ppp`. It is written in **Rust**.
The original is a native macOS app in [another repository](https://github.com/CptChangotra/PreviewPlusPlus);
nothing for macOS belongs here.

All coding agents and human contributors follow the same rules. [rust/ARCHITECTURE.md](rust/ARCHITECTURE.md)
explains how the parts fit together. Read it first.

---

## 1. What matters

### Make the user's life simpler
- That is the first goal of every change. Prefer smart defaults, obvious behaviour and fewer steps over
  settings, dialogs and clutter.
- What the app says is for people who have never seen its source: short sentences, no jargon.

### Offline, private, small
- The app loads nothing from the internet. The content security policy enforces it for the interface.
  Only `crates/update` talks to the internet by itself, and only to GitHub.
- No Electron, no Node, no Python at runtime. The interface is Rust compiled to WebAssembly, in the
  web view that the system brings along.
- New dependencies need a good reason, a licence that fits GPL-3.0-or-later, and the maintainer's consent.
- Use what the system offers before writing it yourself: Windows' own text recognition, trash, file
  dialogs and accent colour; on Linux Tesseract, GTK and the portals.

### Fast
- Long work belongs off the thread that draws, and off the server's async threads (`spawn_blocking`).
- Signals in the interface should be fine-grained: typing, scrolling and dragging must not redraw
  what has not changed.

### Files are safe
- Paths inside a workspace go through `library::Folder`. Every change names the version of the file it was
  made for. Files are swapped in whole. What comes from outside is copied, never moved, and what is
  deleted goes to the trash.
- Text files keep their encoding, line ends and indentation.
- The rules at the end of [ARCHITECTURE.md](rust/ARCHITECTURE.md#rules-that-must-hold) hold without exception.

---

## 2. How to work

- **Small, focused changes.** One feature or fix at a time, without unrelated edits.
- **Many small files.** One file per part, named after what it shows or does. A comment at the top says what
  it is for, in plain words. Comments explain why, not what.
- **Layers.** Arrows in ARCHITECTURE.md only point downwards. `ui` talks to `server` over HTTP only, and shares
  nothing with it but `model` and crates without a system underneath.
- **Both systems.** What differs lives in a file of its own, `linux.rs` or `windows.rs`, behind the same
  functions. Paths, line ends and running programs are the usual traps: Windows keeps a program that runs
  locked, and `\` is not a sign to split web addresses at.
- **Shortcuts.** A test makes sure that no two commands share keys. The guide in the app (`Ctrl+K`) lists them
  by itself; keys that work in one place only go into `overlays/shortcuts/catalog.rs`.
- **The database** changes by appending to `MIGRATIONS` in `crates/storage`. Published entries never change,
  and each one gets a test.
- **Comments such as “Swift: TopTabBarView.swift”** name the file of the macOS app that something was carried
  over from. [PARITY.md](rust/PARITY.md) compares both apps part by part.

---

## 3. Commands, in `rust/`

```bash
cargo test                                  # all tests that run anywhere
cargo test -p ui -p desktop                 # the interface's own logic, and the window
cargo clippy --all-targets                  # there should be no hints
cargo fmt --all                             # formatting
cargo xtask ui --debug                      # build the interface, quickly
cargo run -p cli -- serve --documents documents --data target/data
```

[rust/README.md](rust/README.md#working-on-the-code) says what they need. CI runs them on Linux and Windows and
builds both packages, see [.github/workflows](.github/workflows). How to publish a version is in
[rust/packaging/RELEASING.md](rust/packaging/RELEASING.md).

---

## 4. Before you call it done

- [ ] It makes something simpler for the user, and adds no clutter.
- [ ] New behaviour and what could break next to it have tests. A fixed bug has a test that failed before.
- [ ] `cargo test`, `cargo test -p ui -p desktop`, `cargo clippy --all-targets` and `cargo fmt --all --check` pass
      after the last edit.
- [ ] You have looked at it in the running app, in light and dark, and with a split view if it is about documents.
- [ ] The docs still tell the truth: README, `ppp --help`, and PARITY.md if the apps differ now.
- [ ] You say plainly what you have run and what you could not check, for example on the other system.
