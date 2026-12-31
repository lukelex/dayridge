# Landscape gallery

Each scene defines its source ID, terrain color, shoreline, snowline and
optional [SVG layer](../../../../assets/svg/). The shared [renderer](../../daylight.rs)
uses those inputs for both procedural and illustrated scenes. Start with
procedural geometry for new scenes. Keep specialized drawing code beside
the definition and register it at the end of `landscapes!` to preserve
existing gallery slots. Alpine Lake keeps its empty protocol ID.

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
