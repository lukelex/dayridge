# Landscape gallery

For new scenes and revisions, follow the [illustration requirements](../../AGENTS.md#illustrate-every-landscape),
[scene realism review](../../AGENTS.md#review-each-scene-for-realism)
and [visual comparison checklist](../../AGENTS.md#verify-before-handing-off).

See [Alpine Lake](alpine-lake/mod.rs) and its [illustration](alpine-lake/illustration.rs)
for an example of a painted scene.
Define `LANDSCAPE` in the scene module and append its entry to `landscapes!`
in the [renderer](../../daylight.rs) to preserve existing gallery slots.
Alpine Lake keeps its empty protocol ID.

## Register the scene for browsers

1. Use a permanent lowercase, hyphenated `scene:<id>` and put its Rust
   source in `scenes/<id>/`. Add the defaults in `effects/scenes.json` and
   the smoke fixture in `bench/budget.rs`. Keep new rendering inputs
   covered by `build.rs`.
2. Add the `Terrain` variant to `places!` in [catalogue.rs](../catalogue.rs).
   Supply the display name, location, category IDs (primary first), and
   featured flag. Preserve local spelling and diacritics. The existing
   place strip defaults to `assets/places/Name, Location.png`; give its
   basename without `.png` as the final argument if it differs. Catalogue
   order comes from `landscapes!`. Clients never need their own ID list.
3. Inspect `dayridge thumbnails --json --scene <id> --regenerate` at
   320×180 and 640×360. Check that the silhouette, foreground and focal
   point remain distinct. If needed, adjust the fixed daylight hour or
   foliage date for that variant in `appearance` in
   [thumbnails.rs](../thumbnails.rs). The request is part of the cache key.
   Avoid local inputs, labels and weather history.
4. Choose secondary groups for prominent visible features. Review
   `--featured` together, keeping three distinct compositions per primary
   category. Update gallery examples and counts, then run the
   [validation checks](../../../../AGENTS.md).

## Drawing the scene

- Every new scene requires its own cel-shaded vector paths in
  `scenes/<id>/illustration.rs`. Register it in `paintings!` in [paint.rs](../paint.rs).
  In `land`, draw the far shore and everything that should appear in the
  reflection. Extend the opaque backdrop across panoramas and cover the
  frame from y=565 to the waterline or bottom in the 1600×900 drawing.
  The renderer records the silhouette for lighting, fog and snow.
  In `near`, add boats, branches and other foreground details after
  reflections. Reset local transforms before returning from either layer.
- Only when maintaining existing layers such as Tuscany's fields and the Grand Canyon's mesas:
  `ridges(x)` returns five heights, far to near, measured down from the top.
  Panoramas sample outside `0..=1`. Continue the profile or use `terrain::extend`.
- Override the fields you need in `Render` and inherit `..super::Render::DEFAULT`.
  Each `layers` entry gives the material, shadow color and sunlit color for
  the corresponding ridge. `focus` sets the horizontal anchor for narrow crops.
- `landmark` pairs bounds `(left, width, height, bottom)` in a 1600×900
  drawing with a function that paints the shoreline mask once per frame.
  `water`, `pigment` and `moon_trail` control surface detail, tint and
  highlight strength (at the shore, then added toward the viewer).
- Choose a `climate` and set `south` for southern seasons. `aurora` also
  enables the corresponding ambient schedule. Check the daily frame budget.
- Existing SVG illustrations such as [Anse](../../../../assets/svg/anse.svg)
  keep their dedicated artwork in `assets/svg/`.
  `Render::artwork` selects how the renderer interprets its colors and alpha.

Regenerate previews from the project root after intentional artwork changes:

```sh
for scene in $(target/release/dayridge scenes); do
  target/release/dayridge render "$scene" "src/dayridge/daylight/scenes/$scene/preview.png" \
    --size 480x270 --at 2026-06-21T18:00:00Z --location 45,0 --season 2026-04-11 --weather sun
done
```

| Scene | Preview |
| --- | --- |
| [algonquin](algonquin/mod.rs) | ![algonquin](algonquin/preview.png) |
| [alpine-lake](alpine-lake/mod.rs) | ![alpine-lake](alpine-lake/preview.png) |
| [anse](anse/mod.rs) | ![anse](anse/preview.png) |
| [arashiyama](arashiyama/mod.rs) | ![arashiyama](arashiyama/preview.png) |
| [bora-bora](bora-bora/mod.rs) | ![bora-bora](bora-bora/preview.png) |
| [dolomites](dolomites/mod.rs) | ![dolomites](dolomites/preview.png) |
| [fuji](fuji/mod.rs) | ![fuji](fuji/preview.png) |
| [geiranger](geiranger/mod.rs) | ![geiranger](geiranger/preview.png) |
| [grand-canyon](grand-canyon/mod.rs) | ![grand-canyon](grand-canyon/preview.png) |
| [highlands](highlands/mod.rs) | ![highlands](highlands/preview.png) |
| [iguazu](iguazu/mod.rs) | ![iguazu](iguazu/preview.png) |
| [jokulsarlon](jokulsarlon/mod.rs) | ![jokulsarlon](jokulsarlon/preview.png) |
| [lofoten](lofoten/mod.rs) | ![lofoten](lofoten/preview.png) |
| [milford](milford/mod.rs) | ![milford](milford/preview.png) |
| [patagonia](patagonia/mod.rs) | ![patagonia](patagonia/preview.png) |
| [reynisfjara](reynisfjara/mod.rs) | ![reynisfjara](reynisfjara/preview.png) |
| [sossusvlei](sossusvlei/mod.rs) | ![sossusvlei](sossusvlei/preview.png) |
| [tuscany](tuscany/mod.rs) | ![tuscany](tuscany/preview.png) |
| [zhangjiajie](zhangjiajie/mod.rs) | ![zhangjiajie](zhangjiajie/preview.png) |
| [kirkjufell](kirkjufell/mod.rs) | ![kirkjufell](kirkjufell/preview.png) |
| [mount-bromo](mount-bromo/mod.rs) | ![mount-bromo](mount-bromo/preview.png) |
| [lake-tekapo](lake-tekapo/mod.rs) | ![lake-tekapo](lake-tekapo/preview.png) |
| [provence](provence/mod.rs) | ![provence](provence/preview.png) |
| [white-sands](white-sands/mod.rs) | ![white-sands](white-sands/preview.png) |
| [kilauea](kilauea/mod.rs) | ![kilauea](kilauea/preview.png) |
| [monument-valley](monument-valley/mod.rs) | ![monument-valley](monument-valley/preview.png) |
| [serengeti](serengeti/mod.rs) | ![serengeti](serengeti/preview.png) |
| [cappadocia](cappadocia/mod.rs) | ![cappadocia](cappadocia/preview.png) |
| [salar-de-uyuni](salar-de-uyuni/mod.rs) | ![salar-de-uyuni](salar-de-uyuni/preview.png) |
| [mont-saint-michel](mont-saint-michel/mod.rs) | ![mont-saint-michel](mont-saint-michel/preview.png) |
| [bagan](bagan/mod.rs) | ![bagan](bagan/preview.png) |
| [santorini](santorini/mod.rs) | ![santorini](santorini/preview.png) |
| [ha-long-bay](ha-long-bay/mod.rs) | ![ha-long-bay](ha-long-bay/preview.png) |
| [moraine-lake](moraine-lake/mod.rs) | ![moraine-lake](moraine-lake/preview.png) |
| [meteora](meteora/mod.rs) | ![meteora](meteora/preview.png) |
| [kyoto](kyoto/mod.rs) | ![kyoto](kyoto/preview.png) |
| [neuschwanstein](neuschwanstein/mod.rs) | ![neuschwanstein](neuschwanstein/preview.png) |
| [banaue](banaue/mod.rs) | ![banaue](banaue/preview.png) |
| [gasadalur](gasadalur/mod.rs) | ![gasadalur](gasadalur/preview.png) |
| [kinderdijk](kinderdijk/mod.rs) | ![kinderdijk](kinderdijk/preview.png) |
| [venice](venice/mod.rs) | ![venice](venice/preview.png) |
| [giza](giza/mod.rs) | ![giza](giza/preview.png) |
| [glenfinnan](glenfinnan/mod.rs) | ![glenfinnan](glenfinnan/preview.png) |
| [hong-kong](hong-kong/mod.rs) | ![hong-kong](hong-kong/preview.png) |
| [chongqing](chongqing/mod.rs) | ![chongqing](chongqing/preview.png) |
| [angkor-wat](angkor-wat/mod.rs) | ![angkor-wat](angkor-wat/preview.png) |
| [great-wall](great-wall/mod.rs) | ![great-wall](great-wall/preview.png) |
| [petra](petra/mod.rs) | ![petra](petra/preview.png) |
| [golden-gate](golden-gate/mod.rs) | ![golden-gate](golden-gate/preview.png) |
| [shirakawa-go](shirakawa-go/mod.rs) | ![shirakawa-go](shirakawa-go/preview.png) |
| [rio-de-janeiro](rio-de-janeiro/mod.rs) | ![rio-de-janeiro](rio-de-janeiro/preview.png) |
| [tigers-nest](tigers-nest/mod.rs) | ![tigers-nest](tigers-nest/preview.png) |
