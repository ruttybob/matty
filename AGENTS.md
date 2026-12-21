# Agent guide

- The plan of record is `docs/PLAN.md`. Work is tracked as GitHub issues
  (milestone → epic → task, as sub-issues); link the task from every pull
  request.
- Every pull request follows `.github/pull_request_template.md`. When the
  change is visible in the app, attach before and after screenshots of the
  same view at the same window size (plus dark mode for color changes, and a
  video or GIF for motion). Otherwise write "Not applicable" with the reason.
  Do not open a pull request for a visible change without them.
- Screenshots never go in this repository (CI rejects new images under
  `docs/`). Push them to `karyalabs/assets` under `matty/<PR number>/` and
  link the `https://raw.githubusercontent.com/karyalabs/assets/main/...`
  URLs from the PR body.
- How CI, releases and the other Karya Labs repositories fit together:
  `docs/engineering-process.md`. Releases: `docs/releasing.md`.
- Reusable UI comes from gpuicn; never build a local substitute for a gpuicn
  component in Matty.
- A change to the main window's chrome, focus or keymap is tested the way it
  is used (pointer moved and clicked, keys pressed with focus where a user
  has it, never only by dispatching the action), and the five minute walk in
  `docs/journeys/first-minutes.md` is run in the app before the pull request
  opens. A shortcut is a row in `actions::bindings()` and nowhere else.
- Building and testing (this fork): `python3 scripts/prepare-gpui.py` materialises
  `vendor/gpui/` (gitignored) from `patches/gpui/series.json` before Cargo runs,
  otherwise the `gpui` crate is not found (`docs/PINS.md`); the toolchain is pinned
  in `rust-toolchain.toml`. Tests run per crate — `cargo test -p <crate>`; the
  workspace suite is heavy. On the owner's MacBook pi hands
  `cargo build|check|clippy|test|fetch|run` to `~/pets/dotfiles/mini-cargo`:
  the build runs on the Mac mini, the binary comes back into `target/`, and `run`
  launches it here. Worktrees live under `~/pets/worktrees/matty/<name>` on
  `feat/<name>` from `origin/master`.
