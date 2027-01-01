# Daylight wallpaper scenes

Apply these rules to built-in landscapes and their shared renderer. Use
[Fuji](daylight/scenes/fuji/mod.rs) as the reference for visual quality and rendering
cost. Give each location its own composition, palette and materials.

## Before editing

1. From the Dayridge root, save a release `dayridge`
   baseline using [the benchmark instructions](../../tests/daylight-performance.md).
   Keep it outside the build directory. Render the existing scene first.
2. Pick a real viewpoint. Use reference photographs to study the skyline,
   landforms, scale and light. Identify the focal point, the shapes that
   make the place recognizable and where the eye can rest behind desktop UI.
3. Start with one scene. Keep location-specific work in its Rust module or
   artwork. Change shared rendering only when the effect belongs across scenes.

## Categorize scenes automatically

When adding a scene or changing existing artwork, inspect the affected
daytime renders at gallery size and update their metadata in
[`places!`](daylight/catalogue.rs) as part of the task. For a catalogue
audit, check **every registered scene**, filling gaps and correcting stale
assignments. Make these decisions yourself using the following rules:

- Choose the primary category from the dominant visible subject. For
  example, Kīlauea shows a volcanic crater, so use `MOUNTAINS` even though
  the viewpoint is on an island. Put that category first.
- Use the existing categories: `MOUNTAINS`, `COASTS`, `LAKES`, `FORESTS`
  and `DESERTS`. Add a secondary category only when someone browsing it
  would reasonably want this view. Never categorize by weather, time of
  day or season.
- Preserve published IDs and registry order. Check names, diacritics and
  locations. Keep three visually distinct featured scenes per primary
  category. Rebalance affected groups when moving a featured scene.
- Follow the [registration guide](daylight/scenes/README.md#register-the-scene-for-browsers).
  Verify `scenes --json`, inspect `thumbnails --json --featured` and the
  affected `--category` results using an isolated cache, then run
  `cargo test --locked --test cli catalogue::`.

Store the decisions in Dayridge's registry metadata. Keep catalogue queries
offline and free of model calls, rendering and client-side category lists.

## Paint a recognizable place

- Block in the largest light and dark shapes first. At gallery size, the
  location should read from its silhouette, overlaps and proportions alone.
  Avoid repeating a centered valley, level shore and matching foregrounds.
- Give prominent forms internal structure. Follow gullies with snow, rock
  strata with ledges and field contours with furrows. Use irregular clusters
  and occasional scale cues such as trees, paths or buildings. Avoid uniform
  noise, identical spacing and visible repeats.
- Reserve the strongest edges and detail for the focal point and nearby
  objects. Reduce contrast, saturation and detail toward the horizon.
  Keep quiet areas even at full desktop resolution.
- Let sun and moon direction change which faces are lit. Keep shaded areas
  coherent under overcast skies. Respect occlusion: a hidden sun should lose
  its direct glint. Reflect the actual shoreline and break it into horizontal
  strokes appropriate to the water, distance and weather.
- Anchor geography and detail to scene coordinates. Use the existing `View`
  for crops and panoramas. Frame-relative elements are for near objects such
  as Fuji's cherry branch. Changing time, weather, resolution or season must
  preserve the underlying shapes, including branches when leaves fall.

## Keep rendering light

- **Run the smoke check first** for performance validation. Never launch
  the full benchmark separately or run all ignored tests. Stop after a
  clean smoke result. If blocked, report why. Keep any additional artwork
  or pixel comparisons focused on the affected scenes where supported.
- The cumulative Daylight budget is fixed at `c812e664`. Do not move it
  without explicit approval. Run `cargo test --locked --lib daylight_budget
  -- --ignored --nocapture` from the Dayridge root with `DAYRIDGE_DOTFILES`
  set as described in the [root guide](../../AGENTS.md) before shipping renderer or
   scheduler changes. Use the smoke sample; the remaining cases run
   automatically only on a confirmed breach. Both references must pass:
  at most 5% more CPU, 2 MiB more peak RSS and no additional idle wakeups.
  Offset excess cost before shipping. Extend the workload for any new
  conditional effect; always test the conditions which actually activate it.
- Preserve scheduled still frames, power controls and worker limits. Add no
  idle work, polling, animation loop, network request or resident process.
- Compute palettes and geometry once per frame, column or scanline. Reuse
  samples for reflections. Restrict expensive detail to visible regions and
  skip it entirely for other scenes. Prefer small indexed masks to extra
  full-frame buffers. Release scratch storage before encoding.
- Keep the default path cheap when seasons, weather or ambient changes are
  off. Do not trade more CPU or wakeups for a faster wall-clock result.

## Verify before handing off

Run from the Dayridge root. This example renders a fixed
spring evening into an isolated cache. Substitute the target scene and use
separate cache directories for before and after; `daylightInspect` overwrites
its last preview.

```sh
cargo build --locked --release --bin dayridge
cache=$(mktemp -d)
XDG_CACHE_HOME="$cache" target/release/dayridge daylightInspect \
  '{"source":"scene:fuji","time":1782064800000,"latitude":45,"longitude":0,"preview":true,"weather":"sun","seasonDate":"2026-04-11"}'
cargo test --locked --lib dayridge::
```

- Inspect actual images at gallery size and full resolution. Compare matching
  inputs at noon, low sun, night and overcast or snow; include seasonal
  extremes and the defaults with `seasonDate` and `weather` omitted. Check
  portrait and ultrawide edges, reflections, clipping and repeated patterns.
  Use `daylightGallery` to check unaffected scenes against the baseline.
- Add focused Rust tests for shape, lighting or seasonal invariants. Use
  `scheduled_frames` for pixel-preserving changes. For intentional artwork
  changes, use `landscape_frames` (optionally set `DAYLIGHT_SCENES` to a
  comma-separated list of scene names). `fuji_frames` covers more seasons
  specifically for Fuji.
- Compare release builds at 1080p, 4K and 5120×1440. For new scenes, name a
  comparable existing scene. Report wall time, total CPU time and peak RSS
  per frame, separating default from seasonal results. Investigate repeatable
  increases above 5% CPU, 10% wall time or 2 MiB peak RSS at any resolution.
  Optimize or explain the tradeoff before expanding the change.
- Share matching previews, measurements and untested cases. CPU time is a
  proxy for energy use; only claim battery savings with power measurements.
  Leave live wallpaper selections untouched and remove temporary caches.
