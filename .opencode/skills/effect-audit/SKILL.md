---
name: effect-audit
description: Audit Dayridge effects with matched renders, visually judge their impact and apply scene defaults automatically.
---

# Audit landscape effects

Run from the Dayridge root. Read `AGENTS.md`, `src/dayridge/AGENTS.md`
and `tests/daylight-performance.md`. Decide and apply defaults without
asking for approval unless explicitly asked for a report only. Leave live
wallpapers, private settings and unrelated edits untouched.

## Collect evidence

1. Build with `cargo build --locked --release`. Save the executable outside
   `target/` and capture a matching control render before instrumentation.
   For example, in a fresh temporary directory `$work`:

   ```sh
   cp target/release/dayridge "$work/before"
   XDG_CACHE_HOME="$work/cache" "$work/before" render tuscany "$work/control.png" \
     --size 960x540 --at 2026-06-21T12:00:00Z --location 45,0 \
     --weather cloud-sun --season 2026-06-21
   ```

2. Use Python 3.9+, ImageMagick 7 (`magick`) and Cargo. The helper copies
   the current defaults into its report, builds offline and compares the
   normal release CLI with one effect toggled. Run a focused check:

   ```sh
   python3 .opencode/skills/effect-audit/audit.py "$work/check" --scene tuscany --scene lofoten --scene fuji
   magick compare -metric AE "$work/control.png" "$work/check/tuscany/summer.png" null:
   ```

   Require zero control error and nonzero `changed_pixels` for Tuscany
   summer cloud shadows and Lofoten active aurora. Investigate failures
   before continuing. Check at least one positive example for each probe;
   flag probes with no positive example as unverified.

3. For the requested scope use a fresh directory:

   ```sh
   python3 .opencode/skills/effect-audit/audit.py "$work/gallery"
   ```

   Default: all scenes, five effects. Repeat `--scene ID` or `--effect NAME`
   to narrow. Use `--size 1920x1080` for close calls. See `CASES` and
   `PROBES` in `audit.py` for exact coverage. Weather-history effects like
   inversion and sun pillars need scheduled fixtures and are outside this
   audit. List omissions. Never treat an untested effect as dispensable.

## Review and deliver

For each cell in `matrix.json`, inspect the scene and shared Rust gates.
Read the actual `<scene>/<case>.png` and `<case>-toggle-<effect>.png`
images for every changed pair, side by side at gallery size and at native
scale around affected details. `enabled` describes the first image;
the second reverses that setting alone. Use `magick ON OFF -compose difference
-composite -auto-level DIFF.png` to locate changes only. Identical variants
are omitted. Metrics use the largest absolute RGB channel delta per pixel
on a 0–255 scale. Small highlights can matter even with a tiny frame mean.

Keep raw samples. Fill each cell's fields:

- `impact`: `high` for a defining feature, `medium` for clear depth,
  material or lighting cues, `low` for subtle useful detail, `negligible`
  for no perceptible benefit even on close inspection, `inactive` for
  source-confirmed exclusions, `uncertain` for insufficient evidence.
- `reason`: cite a case and visible region or the source gate. Rate the
  strongest credible condition. Preserve rare events and interactions.
  Unchanged samples alone cannot establish inactivity. Without image
  access leave affected cells `unreviewed` and explain the limitation.
- `decision`: `retain`, `enable` or `disable`. Retain uncertain and
  unreviewed settings. Disable confirmed no-ops or effects with negligible
  benefit even under their strongest conditions at desktop resolution.
  Enable useful effects only where appropriate to the geography, materials
  and performance budget. Preserve the scheduler limits for auroras.

Merge the reviewed cells into `effects/audit.json`, retaining other scenes
and effects with their original fixture metadata. Apply each decision directly
to the corresponding enabled-name list in `effects/scenes.json`. Preserve
all other names. Rebuild, compare the combined result to the saved baseline
and verify each changed default against an explicit CLI override. Run the
repository checks. Revert your own changes that introduce regressions,
record the reason and report any blocked checks. No manual approval step.

Validate with `python3 -m json.tool REPORT >/dev/null`. Compare with any
prior review by scene and effect. Return the path, compact matrix, changed
ratings, evidence for candidates and missing coverage. Keep the evidence
until review is complete; remove disposable caches. Pixel differences
do not measure cost. For performance validation follow the prescribed
smoke gate only; report CPU, wall and peak RSS separately if available,
including blockers. Never attribute whole-frame timings to one effect.
