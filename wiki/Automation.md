# 5. Follow daylight from a desktop shell

`render` gives you a permanent image. The lower-level `daylight` command
returns a cache location and, when asked, a suggested time for the next
frame. Dayridge exits after each request. Your shell owns the timer.

## Try one frame

This example uses GNU `date` and `jq`. It writes to the daylight cache
without applying anything to the desktop.

```sh
request=$(jq -nc --argjson now "$(date +%s%3N)" \
  '{source:"scene:fuji", time:$now, preview:false, scheduled:true}')
frame=$(dayridge daylight "$request")
printf '%s\n' "$frame" | jq .
```

`time` and `next` are **Unix milliseconds**. `url` is a local file URI.
`native` maps output names to extra frame slots when multiple resolutions
are requested. With no displays the full frame is 3200×1800. Set `preview`
to `true` for 640×360. The next call can replace the same cached PNG.

The JSON scene identifier is `scene:` followed by the name from `scenes`,
except for `alpine-lake`, which uses the empty string. Optional fields
include `latitude` and `longitude` together, `weather`, `seasonDate` and
`ambient`. Supply current weather from your own source if desired.

## Apply it and schedule the next request

Read [the desktop setup](Desktop.md) before running this step. It replaces
the shared wallpaper. Use the `frame` variable from the preceding example.

```sh
url=$(printf '%s\n' "$frame" | jq -er .url)
dayridge choose "$url" --scheduled --skip-fullscreen
```

1. On success, schedule one wakeup at `next`. Near the horizon the next
   frame may be one minute away. In deep night it can be fifteen minutes.
2. Exit code `3` means fullscreen activity blocked a change. Wait for a
   fullscreen event or the next deadline. Other errors need attention;
   avoid immediately retrying a failed command in a loop.
3. At the deadline or after resume, regenerate `request` with the current
   time. Discard stale frames after clock or display changes.

For different screen sizes, include a `displays` array of objects such as
`{"name":"DP-1","width":2560,"height":1440}`. Pass the returned `native`
object as compact JSON with `--native-frames` on the scheduled `choose`.
Avoid overlapping requests: the frame slots under
`$XDG_CACHE_HOME/qs-daylight` are shared with compatible Quickshell clients.

## Place labels

`dayridge render fuji fuji.png --show-place` draws “Mount Fuji, Japan”
at the bottom right. Choose `top-left`, `top-right`, `bottom-left` or
`bottom-right` after the flag to set the corner. The name comes from the
scene; `--location` controls the light.

Labels start hidden. To set a default for exports and scheduled landscapes,
add `showPlace` to the `wallpaper` object in `~/.config/dayridge/config.json`:

```json
{"wallpaper":{"showPlace":"top-left"}}
```

Use `--show-place off` to hide the label for one export. A `daylight`
JSON request can override the preference with its own `showPlace` string.

## Enhanced lighting

Enhanced lighting defaults to on. For standard lighting in exports and
scheduled landscapes, set `enhancedLighting` inside the existing `wallpaper`
object in `~/.config/dayridge/config.json`:

```json
{"wallpaper":{"enhancedLighting":false}}
```

Use `--enable-effect enhanced-lighting` for one export. A `daylight` JSON
request can override the preference with a top-level `enhancedLighting` boolean.

**Next:** [Inside Dayridge](Internals.md) · [Wiki home](README.md)
