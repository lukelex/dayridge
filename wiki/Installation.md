# 1. Install Dayridge

Rendering from current source needs Linux, GLib and GdkPixbuf. A graphical session
is optional. On Arch Linux, install the runtime packages:

```sh
sudo pacman -S --needed glib2 gdk-pixbuf2
```

On Debian or Ubuntu, `libgdk-pixbuf-2.0-0` pulls in GLib. Current builds embed
resvg and the SVG artwork. The v0.1.0 binary also needs an SVG
loader (`librsvg` on Arch or `librsvg2-common` on Debian and Ubuntu).

## Release binary

Download `dayridge-linux-x86_64` and `SHA256SUMS` from the
[v0.2.0 release](https://github.com/lukelex/dayridge/releases/tag/v0.2.0)
into the same directory. The executable is dynamically linked against the
system libraries. If your distribution has glibc older than 2.39, build locally.

```sh
sha256sum -c --ignore-missing SHA256SUMS
install -Dm755 dayridge-linux-x86_64 "$HOME/.local/bin/dayridge"
export PATH="$HOME/.local/bin:$PATH"
dayridge --version
```

Expect `dayridge 0.2.0`. Add `~/.local/bin` to your shell's startup PATH
if it disappears in a new terminal.

For dotpkg, use `dayridge-v0.2.0-linux-x86_64.tar.gz` and its SHA-256
from `SHA256SUMS`. The archive contains `dayridge/dayridge`. dotpkg strips
the first directory, so map `source: dayridge` to `$HOME/.local/bin/dayridge`.

## Build from current source

Install Rust 1.81 or newer, Cargo, a C toolchain, `pkg-config` and the GLib
and GdkPixbuf development files. On Arch use `base-devel` and `rust` with the
runtime packages above. On Debian use `build-essential`, `pkg-config`,
`libglib2.0-dev` and `libgdk-pixbuf-2.0-dev` plus a recent Rust toolchain.

```sh
git clone https://github.com/lukelex/dayridge.git
cd dayridge
cargo install --locked --path .
dayridge --version
```

Git needs credentials for private repositories. Cargo normally installs
under `~/.cargo/bin`. No Quickshell checkout is required.

**Next:** [Render a landscape](Landscapes.md) · [Wiki home](README.md)
