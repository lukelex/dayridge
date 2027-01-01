---
name: effect-audit
description: Visually compare Dayridge effects on selected landscapes when reviewing artwork or choosing scene defaults.
---

# Review landscape effects

Use this on demand for the scenes being added or revised. Use the scenes the
user named or the ones affected by the artwork change. If the scope is unclear,
ask which scenes to inspect. Reserve `--all` for an explicit gallery review or
a substantial shared renderer change.

## Compare

Run from the Dayridge root with Python 3.9+, Cargo and ImageMagick 7. The helper
builds offline, isolates HOME and XDG paths and writes comparisons to a new
directory. For example:

```sh
work=$(mktemp -d)
python3 .opencode/skills/effect-audit/audit.py "$work/views" --scene tuscany --effect cloud-shadow
```

Repeat `--scene` and `--effect` as needed. Omitting `--effect` checks all five.
Each PNG shows the default on the left and one override on the right. The
filename names the override. Identical pairs are listed in the terminal.

Inspect the actual images at gallery size and around relevant details. Try
`--size 1920x1080` for close calls or `--size 5120x1440` for panorama edges.
For southern winter snow, use `--season 2026-07-22` to keep the full moon
fixed while changing the landscape date. Check the scene and shared Rust
conditions before judging a missing effect. Inversions and sun pillars need
scheduled weather history and are outside these comparisons.

## Decide

Keep subtle, rare and uncertain effects. Change a default only for a clear
visual reason, such as improving depth or removing an implausible reflection.
Small pixel differences and identical samples do not establish render cost.
Preserve aurora scheduling limits. If images are unavailable, leave defaults
alone and explain the limitation.

For a review, summarize the visible differences and any missing coverage.
When choosing or updating defaults, follow `AGENTS.md`, `src/dayridge/AGENTS.md`
and `tests/daylight-performance.md`. Save the release baseline and a matching
render before editing. Change only the relevant entries in `effects/scenes.json`.
Rebuild and verify each change against the baseline with the explicit override.
Run the required checks and report any blockers.

Keep comparisons temporary. Share useful examples when requested and remove
disposable output. Do not maintain a repository audit report.
