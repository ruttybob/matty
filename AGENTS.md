# Agent guide

- The plan of record is `docs/PLAN.md`. Work is tracked as GitHub issues
  (milestone → epic → task, as sub-issues); link the task from every pull
  request.
- Every pull request follows `.github/pull_request_template.md`. When the
  change is visible in the app, attach before and after screenshots of the
  same view at the same window size (plus dark mode for color changes, and a
  video or GIF for motion). Otherwise write "Not applicable" with the reason.
  Do not open a pull request for a visible change without them.
- Screenshots never go in a git repository (CI rejects new images under
  `docs/`). Publish them as a pull request artifact on the PR's Artifacts tab
  with `scripts/pr-screenshots.py <PR> --pair "<view>" before.png after.png`
  (one `--pair` per view and theme; it embeds the images, ties the artifact
  to the head commit, and the same `--name` adds a new version). Then point
  the PR body's Screenshots section at
  `https://github.com/karyalabs/matty/pull/<PR>/artifacts`. A person can also
  drop images straight into the PR description. Do not push PR screenshots
  to `karyalabs/assets`; it keeps only images with a stable home (README,
  website, release notes).
- Any visible change to the desktop or phone app also updates the design system
  document in the same piece of work: the catalogue in `scripts/design-doc/`
  and the screen's editable design in the document (`docs/design-doc.md`).
- How CI works: `docs/CI.md`. Releases: `docs/releasing.md`.
- Reusable UI comes from gpuicn; never build a local substitute for a gpuicn
  component in Matty. The phone app (`apps/mobile`, Flutter) has its own
  widgets; every decision over Mattermost data stays in Rust, and generated
  code is never edited (`docs/mobile.md`).
- A rule or model that both apps need goes in `crates/matty-model`, which has
  no GPUI, database or network. The apps only turn its answers into views.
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
- Screenshots for a pull request (the template asks for them on a visible
  change): a test cannot make them, as `TestAppContext` has no headless
  renderer and `Window::render_to_image` refuses, and `cargo run` opens a
  preview on this MacBook for development only; they are a GUI check, so
  they come from the mini's desktop through computer-use (2026-12-28).
