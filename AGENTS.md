# Dayridge contributor guide

Dayridge is a standalone Linux wallpaper renderer and manager. The Rust
library and CLI share the same engine. Quickshell is one client; keep the
normal build, tests and headless rendering independent of the dotfiles.

## Commits and style

- Use a short imperative subject in plain language, for example
  `Keep moonlight behind mountain ridges`. Omit area and type prefixes such
  as `[quickshell]`, `[dayridge]` and `feat:`. Older subjects reflect the
  project's history. Group related changes and explain tradeoffs in the body.
- Use Rust 2021 compatible with Rust 1.81. Keep `Cargo.lock` current.
  Follow the existing two-space indentation, UTF-8, LF and final newline.
  Limit formatting to touched code. Avoid unrelated dependency churn.
- Prefer small, direct functions and existing helpers. Keep scene-specific
  math and artwork local. Comment on coordinate systems, invariants and
  performance decisions where the reason would otherwise be hard to see.

## Project boundaries

- `src/main.rs` handles CLI dispatch; `src/dayridge.rs` and its
  submodules own rendering, collections, display state and image processing.
  Keep human diagnostics on stderr and machine-readable output on stdout.
  Preserve exit codes, JSON fields, scene IDs and internal worker invocations.
- `render` must work offline without a display, wallpaper folder or running
  shell. Draw once and exit. The caller schedules the next frame. Add no
  polling, resident process, animation loop or automatic network access.
- Keep external commands bounded. Preserve atomic publication, locking,
  rollback and per-display assignments. Keep the public greeter independent
  of private preferences and collections.
- Update `README.md`, `wiki/` and CLI help when examples or behavior change.
  The GitHub wiki is a separate repository. Verify commands before publishing.
- Every new or revised built-in landscape must use a dedicated, cel-shaded
  vector illustration of the place. Follow the
  [illustration requirements](src/dayridge/AGENTS.md#illustrate-every-landscape)
  before choosing an approach. Do not introduce or restore generic procedural
  terrain, including as a fallback for previews or lower power settings.
- For every new or revised landscape, follow the
  [scene realism review](src/dayridge/AGENTS.md#review-each-scene-for-realism)
  and provide labeled visual comparisons for each affected scene.
- When adding or revising a landscape or auditing the catalogue, automatically
  [categorize scenes from the artwork](src/dayridge/AGENTS.md#categorize-scenes-automatically).
  Include metadata updates in the same change without waiting for a separate request.

## Publishing releases

Commit the version bump in `Cargo.toml` and `Cargo.lock` and update the
download examples in `README.md` and `wiki/Installation.md` on `master`.
Tag that commit so the branch and release report the same version.

For every Linux x86-64 release, run the validation below from the tagged
checkout, then run `bash scripts/package-release target/release/dayridge "$tag"`
in a clean output workspace. Publish all three files from `dist/` together:
`dayridge-linux-x86_64`, `dayridge-$tag-linux-x86_64.tar.gz` and `SHA256SUMS`.
The archive must contain the same executable at `dayridge/dayridge`;
dotpkg relies on this path. Keep the standalone download available.
Before announcing a release, download all three assets into an empty
directory, run `sha256sum -c SHA256SUMS`, extract the archive and run
`cmp dayridge/dayridge dayridge-linux-x86_64` and `./dayridge/dayridge --version`.

## Validation

Run `cargo test --locked`, `cargo build --locked --release` and
`git diff --check` from the repository root. Add regression coverage beside
the behavior or in `tests/cli.rs`. CI tests Rust 1.81 and smoke-tests the
release binary. Manual benchmark CI uses the same smoke check as local runs.

Use temporary HOME and XDG directories and stub display tools in tests.
Never change a live wallpaper or collection for validation without permission.
Verify i3/X11 and Hyprland/Wayland independently for desktop changes. Report
which checks used stubs and which sessions remain untested.

## Renderer and scheduling budgets

**Agents must run the smoke check first.** For performance validation,
use the exact command below. Never start the full matrix separately or
run all ignored tests. Let the command handle escalation. If the smoke
check cannot run, report the blocker. A build error, missing history or
failed fixture is not a reason to launch a longer benchmark.

Before editing scenes or the renderer, read the
[scene guide](src/dayridge/AGENTS.md) and
[benchmark procedure](tests/daylight-performance.md). Save the current
release executable outside `target/` and capture a matching render first.
Use `scheduled_frames` for pixel parity and `landscape_frames` for intentional
art changes. Test new conditional effects with inputs that activate them.

Before shipping renderer or scheduling changes, run on an otherwise idle
machine with full Dayridge and original dotfiles histories:

```sh
export DAYRIDGE_DOTFILES="$HOME/dotfiles"
cargo test --locked --lib daylight_budget -- --ignored --nocapture
```

The command checks all daily schedules and renders one representative case
per scene per distinct reference. Add a smoke case for every new scene.
Stop on a clean smoke run. Only a confirmed render budget breach
triggers the rest of the matrix automatically. Report the scope tested.

- Compare separately against the preceding revision and the fixed dotfiles
  reference `c812e664f5d8f8e9c5ca2abc34ba3b4489938341`. Never move the
  reference or relax thresholds without explicit approval.
- At 1920×1080, 3840×2160 and 5120×1440, each case must stay within **5% CPU**
  and **2 MiB peak RSS** of each reference. No earlier next-frame deadlines,
  additional idle wakeups or increases beyond the daily frame caps.
- Investigate repeatable wall-time increases above 10%. Report CPU, wall
  time and peak RSS separately, along with failed or skipped cases. Resolve
  budget failures before shipping. Only claim energy savings from actual
  power measurements.
