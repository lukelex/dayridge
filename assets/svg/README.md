# SVG artwork

`dayridge.svg` is the logo. The five other SVGs are embedded in the executable
with resvg. Keep each scene self-contained, using paths and gradients without
external images or fonts. See [Anse](anse.svg) for an example. Preserve the
1600×900 root dimensions and viewBox so the renderer can adjust the crop.

To see the finished scenes, run `dayridge scenes` and render any name
from the list, for example `dayridge render fuji fuji.png`.
