# Landscape catalogue and thumbnails

These commands are available in builds from this checkout. They work
offline, with no display server or wallpaper configuration. Each runs once.

## Load the catalogue

```sh
dayridge scenes
dayridge scenes --json
```

The first form prints one stable ID per line in the original gallery order.
The second returns one UTF-8 JSON object on stdout. Reading it requires no
rendering, cache access or image decoding.

| Field | Version 1 |
| --- | --- |
| `version` | Integer `1`. Check it before interpreting the response. |
| `categories` | Ordered array of objects with unique string `id` and display `name`. |
| `scenes` | Ordered array in the same order as `dayridge scenes`. |
| `scenes[].id` | Stable string accepted by `render` and `thumbnails --scene`, including `alpine-lake`. |
| `scenes[].name`, `scenes[].location` | Display strings. Hide the location if it is empty (Alpine Lake). |
| `scenes[].categories` | Nonempty array of category IDs, primary first. |
| `scenes[].featured` | Boolean. The current catalogue has three picks for each primary category. |

Use IDs for joins, selection and any client-side favorites. Keep the order
of both arrays and ignore additional fields. New scenes can appear without
a schema change. For a compact example, this projects the full response
to one scene and its categories using `jq`:

```sh
dayridge scenes --json | jq '.scenes |= map(select(.id == "fuji")) |
  .scenes[0].categories as $ids | .categories |= map(select(.id as $id | $ids | index($id)))'
```

```json
{
  "version": 1,
  "categories": [
    {"id": "mountains", "name": "Mountains"},
    {"id": "lakes-waterfalls", "name": "Lakes & waterfalls"}
  ],
  "scenes": [
    {"id": "fuji", "name": "Mount Fuji", "location": "Japan",
     "categories": ["mountains", "lakes-waterfalls"], "featured": true}
  ]
}
```

## Request visible thumbnails

```sh
dayridge thumbnails --json --featured
dayridge thumbnails --json --category mountains
dayridge thumbnails --json --scene fuji --scene dolomites
dayridge thumbnails --json --scene fuji --size 640x360
dayridge thumbnails --json
```

`--json` is required. Only `--scene` can repeat. Repeated IDs form a set;
category membership (primary or secondary) and `--featured` narrow that
set. An empty intersection succeeds. With no filters the command requests
every scene. Use the catalogue's first category when grouping by primary
subject alone. For example, Fuji also appears in a Lakes & waterfalls query.

`--size` accepts `160x90`, `320x180` (default), `480x270`, `640x360` and
`960x540` in physical pixels. Choose a size for the client's scale factor.
Frames are painted directly at that size, one at a time in one process.
They show the default sky on June 21, 2026 at 45° N, 0° longitude, usually
09:00 UTC. Individual scenes use hours from 08:00 to 15:00 to position
the sun. Fuji uses spring blossoms and
Algonquin uses autumn color. The renderer ignores local time, position,
weather history and label settings. Interactive previews and full-size
`render` calls are independent.

Both result arrays follow catalogue order. `thumbnails` contains only
published RGB PNGs. Each object has string `id`, absolute filesystem
`path`, and integer `width` and `height`. Use a local-file URL conversion
such as Qt's `QUrl::fromLocalFile` when assigning a URL property. Paths may
contain spaces or non-ASCII characters. `errors` holds an `id` and a
human-readable `message` per failed scene. Diagnostics also go to stderr.

Desktop clients can also call `dayridge thumbnails FOLDER URL ...` with the
configured wallpaper folder and local photo URLs. This form checks the folder
against preferences and prints one JSON object per line with `source`, `url`
and `size`. Scene requests start with an option and return a single batch.

For example, `dayridge thumbnails --json --scene fuji` returned this with
an isolated `XDG_CACHE_HOME`:

```json
{
  "version": 1,
  "thumbnails": [{
    "id": "fuji",
    "path": "/tmp/opencode/dayridge-browser.8fNPH6uB/example/dayridge/thumbnails/fuji/320x180/e6ceb17d8d20dd93-c086060592149975a1d50fddd1b3260e520dbdfe9275a8266e7717aa2915944f.png",
    "width": 320,
    "height": 180
  }],
  "errors": []
}
```

| `thumbnails` exit | Meaning | stdout |
| --- | --- | --- |
| 0 | All requested entries succeeded, including empty selections | Version 1 result, empty `errors` |
| 1 | Every requested entry failed | Version 1 result, empty `thumbnails` |
| 2 | Invalid request, including unknown IDs, unsupported sizes or malformed options | Empty; no cache work |
| 4 | Partial failure | Version 1 result with both arrays populated |

Collect stdout through process exit. Keep successful items on exit 4 and
retry only failed IDs. Exit 3 remains reserved for desktop commands.

## Cache lifetime

Dayridge uses `$XDG_CACHE_HOME/dayridge/thumbnails/`, falling back to
`$HOME/.cache/dayridge/thumbnails/` for unset, empty or relative XDG
paths. The base path must be absolute and representable as UTF-8.
Treat returned paths as opaque and disposable. Request them again when
opening the browser or after cache cleanup. Store scene IDs long term.

Each scene and size has one cache slot. A build-time fingerprint covers
the shared renderer and dependency lockfile plus that scene's Rust source,
SVG and effect defaults. The key also covers the actual representative
request and dimensions. Changing one scene's artwork or conditions refreshes
that scene on demand. Shared renderer changes can refresh the whole gallery.

On a hit Dayridge verifies the encoded file's SHA-256 checksum without
decoding pixels. Missing, damaged or incomplete entries are rendered again.
Concurrent callers lock just the requested slot. A new file is published by
atomic rename before old revisions are removed. There is no periodic job.
To bypass hits for a selection, add `--regenerate`:

```sh
dayridge thumbnails --json --scene fuji --regenerate
```

For new artwork see [Register the scene for browsers](../src/dayridge/daylight/scenes/README.md#register-the-scene-for-browsers).
