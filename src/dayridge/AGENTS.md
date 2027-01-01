# Daylight wallpaper scenes

Apply these rules to built-in landscapes and their shared renderer.

## Illustrate every landscape

Every new scene and every artwork revision must use a dedicated, cel-shaded
vector illustration. Use [Bora Bora](daylight/scenes/bora-bora/mod.rs) and
[Meteora](daylight/scenes/meteora/mod.rs) as the visual standard. Use
[Fuji](daylight/scenes/fuji/mod.rs) as a rendering cost reference alongside
the required performance comparisons.

- Draw the actual viewpoint with scene-specific paths. Shape the skyline,
  landforms, illuminated faces, shadows, landmarks and foreground together.
  Keep the vivid palette, sculpted clouds, layered foliage, bold water and
  broken whitecaps where they belong in the view.
- For new scenes, author `daylight/scenes/<id>/illustration.rs` and register
  `land` and `near` together in [paint.rs](daylight/paint.rs). Follow the
  [drawing guide](daylight/scenes/README.md#drawing-the-scene). When revising
  an existing custom Rust or SVG illustration, work in its dedicated artwork.
- Shared brushes, stable variation and procedural effects may support the
  drawing. Keep lighting, seasons, weather and reflections responsive to the
  illustrated geometry. Preserve existing specialized details such as
  Tuscany's fields and the Grand Canyon's mesas.
- Do not build scenery from generic ridge profiles, material shaders, noise
  or a reused composition with different colors and landmarks. A vector
  overlay on generic terrain does not meet this requirement. Use the same
  artwork for thumbnails, previews, scheduled frames and power-saving modes.
  If a scene exceeds budget, optimize the drawing or renderer while keeping
  the illustrated composition.
- Before accepting each scene, compare it with the visual references at
  gallery and desktop sizes. If hiding the landmark reveals interchangeable
  terrain, redraw the surroundings. Apply this check to every scene in a batch.

## Before editing

1. From the Dayridge root, save a release `dayridge`
   baseline using [the benchmark instructions](../../tests/daylight-performance.md).
   Keep it outside the build directory. Render the existing scene first.
   For a new scene, choose an existing scene with similar materials and
   rendering cost as a reference. Save the first draft for visual comparison.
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

## Review each scene for realism

Apply this review to every new or revised landscape, including embedded
artwork. Aim for a believable place in Dayridge's painterly style. Work
through one scene at a time, even in a catalogue-wide change.

1. **Read the silhouette.** Compare a 320×180 render with a photograph
   from the chosen viewpoint. Name the landmark, its most distinctive
   shape and a cue for scale. Cover the fine detail mentally: if a summit,
   tree or roof looks generic, fix its outline and proportions first.
2. **Check the ground under each object.** Trace trunks, foundations,
   waterfall lips and reflections to the surface they meet. Sample the
   local ridge at each object's position or verify the overlap with a
   test. Check again after reshaping terrain. Keep distant objects smaller,
   softer and less saturated than the foreground.
3. **Inspect a native-resolution crop.** Look for straight cutouts,
   identical forks, tiled marks, ruler-straight stripes and blurry noise.
   Break up repetition at the scale of the material. Preserve real
   regularity such as masonry courses and planted rows. Use stable seeds
   tied to scene coordinates so details stay put between frames.
4. **Follow the light.** Compare dawn and dusk for changes in lit faces,
   cast shadows and reflected highlights. Check that the main silhouette
   still reads at midnight. Under cloud cover, soften direct light. Look
   for existing renderer effects before drawing a second shadow or glow.
5. **Render again after corrections.** Identify the visible improvement
   in each scene and any remaining flaw. If a new effect creates a visible
   pattern, obscures the subject or costs more than its benefit warrants,
   simplify it and repeat the comparison.

### Choose details that explain the subject

Use only the rows that fit the location. These examples illustrate
techniques; preserve the chosen viewpoint's own shapes and palette.

| Subject | What to draw and inspect | Example |
| --- | --- | --- |
| Trees and grass | Taper limbs into uneven forks. Leave sky between foliage clusters. Group blades into tufts and reduce their height with distance. | [Serengeti](daylight/scenes/serengeti/mod.rs) |
| Fields and terraces | Follow perspective and slope. Vary bed widths, expose soil or retaining walls and keep flower clusters on the planted crowns. | [Provence](daylight/scenes/provence/mod.rs), [Banaue](daylight/scenes/banaue/mod.rs) |
| Cliffs and peaks | Cut ledges into the profile. Cross sediment beds with fractures, run gullies downhill and collect debris at the foot. Check for evenly spaced bars. | [Monument Valley](daylight/scenes/monument-valley/mod.rs), [Gásadalur](daylight/scenes/gasadalur/mod.rs) |
| Dunes and volcanic ground | Follow wind-shaped crests with subtle ripples. On lava, break bright seams with dark crust and confine emission to hot material. | [White Sands](daylight/scenes/white-sands/mod.rs), [Kīlauea](daylight/scenes/kilauea/mod.rs) |
| Coasts and water | Separate shallow banks from deep water. Anchor boats and pilings to the waterline. Let spray disperse away from the impact point. | [Bora Bora](daylight/scenes/bora-bora/mod.rs), [Hạ Long Bay](daylight/scenes/ha-long-bay/mod.rs) |
| Buildings | Layer foundations, walls, recesses, eaves and roof planes. Align tiles, beams and weathering with the surface. Check that small windows and lights remain subordinate to the silhouette. | [Kyoto](daylight/scenes/kyoto/mod.rs), [Shirakawa-gō](daylight/scenes/shirakawa-go/mod.rs) |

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
  inputs at dawn, noon, dusk and midnight, plus overcast or snow; include seasonal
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
- For **each** revised scene, share labeled **Before** (left) and **After**
  (right) renders at all four times. Match the timestamp, coordinates,
  dimensions, weather, season and effect settings within each pair. Choose
  dates and coordinates where dawn and dusk actually show low sun. For a
  new scene, label the pair **First draft** and **Final**. For batch work,
  provide a gallery or contact sheets indexed by scene and time. Keep
  review artifacts separate from shipped assets and temporary caches.
- Share measurements and untested cases. CPU time is a
  proxy for energy use; only claim battery savings with power measurements.
  Leave live wallpaper selections untouched and remove temporary caches.
