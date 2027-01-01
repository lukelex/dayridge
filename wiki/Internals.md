# 6. Inside Dayridge

Follow `dayridge render fuji evening.png` through the code:

1. [The CLI](../src/main.rs) dispatches `render` to
   [`daylight::export`](../src/dayridge/daylight.rs). The scene,
   dimensions and timestamp become a frame request.
2. `request_at_location` fills in missing coordinates from the system time
   zone. `solar` computes the sun's elevation. The renderer combines it with
   moon phase, terrain and weather to determine illumination.
3. [`View`](../src/dayridge/daylight.rs) places the landscape in
   the requested aspect ratio. [Fuji](../src/dayridge/daylight/scenes/fuji/mod.rs)
   has its own geometry. [Zhangjiajie](../assets/svg/zhangjiajie.svg)
   uses embedded SVG paths for its sandstone pillars and pines. The executable
   includes resvg to rasterize these paths offline.
4. `paint_frame` draws the [sky and clouds](../src/dayridge/daylight/cel.rs)
   first. Terrain materials use bands of light and shade. Fuji and Bora Bora
   use [vector paths](../src/dayridge/daylight/ink.rs) for their silhouettes.
   Lakes sample the finished shoreline before the renderer adds nearby
   rain and snow.
5. `publish` writes a
   temporary PNG beside the destination and publishes the completed frame
   with a rename. No display query or wallpaper setter is needed for export.

The [desktop adapter](../src/dayridge/display.rs) handles display
discovery, layout changes and rollback separately. The
[collection](../src/dayridge/collection.rs) tracks selections by
original path so a mirrored image keeps its identity.

## Verify a change

```sh
cargo test --locked
cargo build --release --locked
target/release/dayridge render fuji check.png --size 1920x1080 \
  --at 2026-06-21T18:00:00Z --location 45,0 --season 2026-04-11 --weather sun
```

Compare the composition with the [README](../README.md). Its preview is
a resized JPEG, so use two full PNGs for pixel comparisons. Renderer changes
also need the [scene checks](../src/dayridge/AGENTS.md) and
[performance tests](../tests/daylight-performance.md). The benchmark checks
all schedules and one representative render per scene per distinct reference. A confirmed regression
automatically runs the rest of the matrix. The fixed historical
comparison needs the original [dotfiles history](../HISTORY.md).

The Rust API and JSON protocol are evolving during the 0.x series. Pin the
release you test against when embedding Dayridge.

[Troubleshooting](Troubleshooting.md) · [Wiki home](README.md)
