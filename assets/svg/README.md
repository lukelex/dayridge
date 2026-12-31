# SVG artwork

`dayridge.svg` is the logo. Five of the 30 landscapes use SVG layers:
Anse Source d’Argent, Arashiyama, Iguazú Falls, Sossusvlei and Zhangjiajie.
The [renderer](../../src/dayridge/daylight.rs) embeds these layers at build
time and adds lighting, weather and other details when it draws a frame.

The other 14 landscapes are drawn directly in Rust. Start with the
[terrain definitions](../../src/dayridge/daylight/terrain.rs) or explore
[Mount Fuji](../../src/dayridge/daylight/scenes/fuji/mod.rs) and
[Tuscany](../../src/dayridge/daylight/scenes/tuscany/mod.rs).

To see the finished scenes, run `dayridge scenes` and render any name
from the list, for example `dayridge render fuji fuji.png`.
