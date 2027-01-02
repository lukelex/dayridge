# 2. Follow the light

Hold the location and season still. Change only the clock:

```sh
dayridge render lofoten dawn.png --at 2026-03-20T06:15:00Z --location 45,0
dayridge render lofoten night.png --at 2026-03-20T00:00:00Z --location 45,0
```

Look at the horizon, the mountain faces and their reflections. The scene
selects the geography. The coordinates select the light. You can watch a
Norwegian village follow the daylight hours of your own city.

The built-in scenes use cel shading. Look for the sharp breaks between
sunlit rock and shadow, and the short strokes of light across the water.
The default sky includes clouds shaped for the landscape. Add `--weather sun`
or `--weather moon` for an open sky, or `--weather cloud-sun` for broken
cloud and softer light. Your own photos keep their original style.

## Override individual effects

```sh
dayridge render fuji night.png --at 2026-06-24T00:00:00Z --location 45,0 \
  --weather moon --enable-effect aurora --disable-effect occlusion
```

Each flag changes one effect for this render only. Repeat the flags in any
order. If you name an effect twice, its last flag wins. The others keep
their [scene defaults](../effects/scenes.json), compiled into the executable.
For a side-by-side comparison of a particular scene, use the
[`effect-audit` skill](../.opencode/skills/effect-audit/SKILL.md).

Choose `cloud-shadow`, `occlusion` (terrain shading), `aurora`, `moon-halo`
or `silver-snow` (moonlit snow). Visibility still depends on lighting,
weather and the scene's surfaces. Enabling moonlit snow won't add snow.

`enhanced-lighting` brightens sunlit wave crests and, in Bora Bora, Fuji
and Lofoten, the solar disc, surrounding glow and cloud highlights. It
defaults to on and produces a standard SDR PNG. No HDR display is required.
Use `--disable-effect enhanced-lighting` for one render or
[save a preference](Automation.md#enhanced-lighting).

## Choose a view

Run `dayridge scenes` for the exact IDs. Current source builds also provide
[names, categories and cached thumbnails](Catalogue.md). Here are all 52,
grouped by subject:

| Subject | Scene IDs |
| --- | --- |
| Peaks and valleys | `alpine-lake`, `fuji`, `dolomites`, `patagonia`, `highlands`, `zhangjiajie` |
| Islands and coasts | `anse`, `bora-bora`, `lofoten`, `reynisfjara` |
| Water and ice | `iguazu`, `geiranger`, `milford`, `jokulsarlon` |
| Forests and fields | `algonquin`, `arashiyama`, `tuscany` |
| Desert and canyon | `sossusvlei`, `grand-canyon` |
| Volcanoes | `mount-bromo`, `kilauea` |
| Reflections | `kirkjufell`, `lake-tekapo`, `salar-de-uyuni`, `mont-saint-michel` |
| Fields and savanna | `provence`, `serengeti` |
| Dunes and rock formations | `white-sands`, `monument-valley`, `cappadocia` |
| Lakes, bays and villages | `moraine-lake`, `ha-long-bay`, `santorini`, `gasadalur` |
| Harbors, canals and monuments | `kinderdijk`, `venice`, `giza`, `glenfinnan`, `hong-kong` |
| Riverfronts and bays | `chongqing`, `golden-gate`, `rio-de-janeiro` |
| Temples, villages and ancient routes | `angkor-wat`, `great-wall`, `petra`, `shirakawa-go`, `tigers-nest` |
| Temples, monasteries and castles | `bagan`, `meteora`, `kyoto`, `neuschwanstein` |
| Rice terraces | `banaue` |

## Control the render

```sh
dayridge render fuji winter.png --size 3840x2160 \
  --at 2026-01-15T08:00:00+09:00 --location 35.4,138.7 \
  --season 2026-01-15 --weather cloud-snow
```

| Option | Meaning |
| --- | --- |
| `--size WIDTHxHEIGHT` | Defaults to 1920×1080. Each side must be 64–32768 pixels, with at most 36 million pixels total. Portrait and ultrawide work. |
| `--at` | RFC 3339 timestamp with `Z` or a UTC offset. Defaults to now. |
| `--location` | Decimal latitude,longitude. South and west are negative. By default Dayridge uses the system time zone's representative city, falling back to an equatorial location based on the UTC offset. |
| `--season` | Optional date for seasonal artwork. Independent of the sun's date, so you can preview spring foliage in today's light. |
| `--weather` | Choose `sun`, `moon`, `cloud`, `cloud-sun`, `cloud-moon`, `cloud-fog`, `cloud-rain`, `cloud-drizzle`, `cloud-snow` or `cloud-lightning`. |

Use `--weather cloud-sun` in daylight to see patches of cloud shadow over
Tuscany, the Scottish Highlands, Provence, the Serengeti, White Sands,
Banaue, the Dolomites, Monument Valley, Bagan, Giza, Glenfinnan, the Great
Wall and Shirakawa-gō. The shadows fade near sunset and under overcast skies.

Low sunlight casts longer shadows across sheltered water in Alpine Lake,
Algonquin, Geirangerfjord, Milford Sound, Hạ Long Bay, Moraine Lake,
Lofoten, the Scottish Highlands, Fitz Roy, Lake Tekapo, Kirkjufell,
Gásadalur and Rio de Janeiro. Look for ripples and reflections
inside the shade, with brighter glints on the open water.

Compare morning and evening in the Serengeti, Provence, Tuscany or the
Dolomites to see tree shadows switch sides. Cloud cover softens them.

Weather is an input you supply. `moon` selects clear conditions; set the
clock to nighttime to see moonlight. The renderer makes no forecast request.
Effects vary by landscape. Output paths must end in `.png`; the parent
directory must exist. A successful render replaces the file atomically.

**Next:** [Set your desktop](Desktop.md) · [Wiki home](README.md)
