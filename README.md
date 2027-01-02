<p align="center"><img src="assets/dayridge.png" width="96" alt=""></p>
<h1 align="center">Dayridge</h1>
<p align="center">Dynamic landscapes for your Linux desktop.</p>

![Dawn over Sossusvlei, noon in Tuscany, evening on Mount Fuji and moonlight over Lofoten](assets/landscapes.jpg)

Dayridge draws 52 cel-shaded landscapes using the position of the sun and moon.
Watch sunlight move across the faces of Mount Fuji or catch the whitecaps
in Bora Bora's lagoon. Each scene has its own cloud formations.
Pick a scene, set the weather and save a PNG at your screen's resolution.
Try `--weather cloud-sun` in Tuscany during daylight for patches of shade
across the fields, or `--weather sun` in Geirangerfjord for morning
shadows on the water. In the Serengeti, look for the acacia's shadow
stretching across the grass at low sun.
Override individual [scene defaults](effects/scenes.json) with `--enable-effect NAME` or
`--disable-effect NAME`. [Combine effects in one render](wiki/Landscapes.md).
Enhanced lighting works on standard displays. Use `--disable-effect enhanced-lighting`
for the original sunlight and reflections, or [save your preference](wiki/Automation.md#enhanced-lighting).
You can also set wallpapers from your own photos, shuffle a collection or
give each monitor a different view.

Each command runs once and exits. Rendering works offline without a display
server. For a wallpaper that follows the day, a desktop shell or scheduler
can [ask Dayridge when to draw the next frame](wiki/Automation.md).

[Browse all 52 landscapes](src/dayridge/daylight/scenes/README.md)

## Render your first landscape

On **x86-64 Linux** with glibc 2.39+, GLib and GdkPixbuf, use
the [v0.5.0 release](https://github.com/lukelex/dayridge/releases/tag/v0.5.0).
Current [source builds](wiki/Installation.md) include the five SVG landscapes
and the resvg renderer in the executable. They need no system SVG loader.
These commands use the [GitHub CLI](https://cli.github.com/) from an account
with repository access. Run them in an empty directory.

```sh
gh release download v0.5.0 -R lukelex/dayridge -p dayridge-linux-x86_64 -p SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS
chmod +x dayridge-linux-x86_64
./dayridge-linux-x86_64 render fuji fuji.png \
  --at 2026-06-21T18:00:00Z --location 45,0 --season 2026-04-11 --weather sun
```

Open `fuji.png` in your image viewer. The command replaces an existing
`fuji.png` and leaves your desktop alone. The preview below shows the same
scene and lighting.

![Cherry blossoms above a lake, with a low sun beside Mount Fuji](assets/fuji.jpg)

With a build from this checkout, add `--show-place` to label the bottom
right corner with “Mount Fuji, Japan”, or use `--show-place top-left` to
move it. See [Automation](wiki/Automation.md) to save a default corner.

To put the command on your path and try your local light:

```sh
install -Dm755 dayridge-linux-x86_64 "$HOME/.local/bin/dayridge"
export PATH="$HOME/.local/bin:$PATH"
dayridge scenes
dayridge render lofoten islands.png --size 2560x1440
```

Prefer Cargo or need system packages? See [Installation](wiki/Installation.md).
You can also [render offline with Docker](wiki/Installation.md#docker).
Library users can keep using Cargo directly.

## Browse built-in landscapes

With a build from this checkout, list the catalogue and request just the
images you need:

```sh
dayridge scenes --json
dayridge thumbnails --json --featured
dayridge thumbnails --json --scene fuji --scene dolomites --size 640x360
```

`scenes` still prints one ID per line. The JSON catalogue adds names,
locations, categories and featured picks. Thumbnails are cached daytime
PNGs, independent of desktop settings. See the [client guide](wiki/Catalogue.md)
for filters, example responses and handling partial failures.

For desktop photos, `dayridge thumbnails FOLDER URL ...` takes the configured
wallpaper folder first and prints one JSON line per photo.

## Where to go next

| I want to… | Read |
| --- | --- |
| Compare one scene at dawn and midnight | [Light, weather and seasons](wiki/Landscapes.md) |
| Put the image on one screen or several | [Your desktop](wiki/Desktop.md) |
| Shuffle my photos and remember favorites | [Collections](wiki/Collections.md) |
| Schedule changes from my own shell | [Automation](wiki/Automation.md) |
| Understand how a frame is drawn and tested | [Inside Dayridge](wiki/Internals.md) |

[Wiki home](wiki/README.md) · [Troubleshooting](wiki/Troubleshooting.md) ·
[Project history](HISTORY.md) · [Release notes](CHANGELOG.md)
