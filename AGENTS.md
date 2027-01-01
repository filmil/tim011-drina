# Instructions

Read README.md first.
It says what this repository is for and how it is laid out.
`docs/design.md` says how the game works, and `docs/history.md` says what
happened.

`AGENTS.md` is the canonical instruction file.
`CLAUDE.md` and `GEMINI.md` are symlinks to it.
Keep them symlinks.

# This repository will be public

It is private while the game is being written, and the owner opens it.
Everything in the history then becomes public, so write every commit for that.

* Everything in it is made for this game, or free to use, with its source and
  license named.
  Do not take pictures, maps, text, rules or music from another game, book or
  film.
* The melody of "March on the Drina" is by Stanislav Binički, who died in 1942.
  Write the arrangement new.
  Do not use the words from 1964, or the arrangement of a recording.
* No ROMs and no system diskettes of others, here or in a release.
* Do not write names of private repositories, paths of your computer, or
  other private details in files, commits or pull requests.

# Rules for the history

* Real people and units are treated with respect, on both sides.
* A fact about the battle has a source in `docs/history.md`.
  What the game makes up is marked there as made up.

# Rules for the code

* The rules of the game are in C for SDCC, and do not touch the hardware.
  Assembly is for drawing, sound, keyboard and disk.
* Host tools and tests are in Rust, without external crates.
* Every feature has a test.
  A change of a rule changes `docs/design.md` too.
* Every source file and build file starts with an SPDX license line.
* Every script is a Bazel target.
* Nothing comes from the host.
  Downloads go into `MODULE.bazel` with a check sum, and under
  `third_party/<name>` with a `LICENSE` file that has the license and says
  where they come from.
* Mark a dependency that only this repository needs for its own build with
  `dev_dependency = True`.

# Verification

Run both before a push:

```
bazel build //...
bazel test //...
```

The build runs Clippy, with warnings as errors, and rustfmt on every Rust
target.
`bazel run //:buildifier` formats the build files.

# Git rules

* Commit titles follow the conventional commit format.
  They decide the version: a merge with a `feat:`, `fix:` or breaking commit
  makes a release.
  Use `docs:`, `test:`, `ci:` or `chore:` for changes that players do not see.
* After the first commit, all changes go through pull requests against `main`.
  Open them as drafts, and mark them ready when the review is done and CI is
  green.
* Name a branch `ai-dev-YYYYMMDD-NONCE-TOPIC`.
  `NONCE` is a few random letters.
* Write the full address of an issue that a change fixes:
  `Fixes: https://github.com/filmil/tim011-drina/issues/NUMBER`.
* Rebase; do not merge `main` into a branch.

# Writing rules

Write short declarative sentences in plain words.
Start every sentence on its own line in markdown.
Do not use em-dashes or en-dashes.
