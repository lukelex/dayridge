# 3. Set a desktop background

Run these commands from the graphical session that owns your screens.

| Session | Install or start | Find output names |
| --- | --- | --- |
| i3 / X11 | `xwallpaper` and `xrandr` | `xrandr --current` |
| Hyprland / Wayland | `awww` with `awww-daemon` running | `hyprctl monitors` |

Install ImageMagick 7 (`magick`) for conversion fallbacks and advanced
framing. Check `echo "$XDG_SESSION_TYPE"` if Dayridge chooses the wrong backend.

**Before applying:** Dayridge uses `~/wallpaper.png` as the shared desktop
image and can replace it. Back it up first if another program owns it.
Stop any competing wallpaper rotation while testing.

```sh
dayridge render fuji fuji.png
dayridge choose "$PWD/fuji.png" --remember
dayridge render tuscany hills.png
dayridge choose "$PWD/hills.png" --remember
dayridge previous
```

The last command returns to Fuji. `--remember` keeps one prior saved layout.
It cannot capture an arbitrary background set by another application. A later
change without `--remember` can discard that snapshot.

## Give one monitor a different view

Replace `DP-1` with a connected output. Start with a shared background so
newly connected screens have a fallback.

```sh
dayridge choose "$PWD/hills.png" --output DP-1 --position fit --remember
dayridge status
dayridge restore
```

`fill` crops to cover the screen, `fit` preserves the whole image, `center`
uses its original size and `stretch` matches both dimensions. A shared
`choose` without `--position` preserves individual assignments. **Setting
`--position` without `--output` resets the layout across displays.**

Run `dayridge restore` after the display backend starts at login. It
reapplies saved files. `previous` instead swaps to the remembered layout.

**Next:** [Shuffle your collection](Collections.md) · [Wiki home](README.md)
