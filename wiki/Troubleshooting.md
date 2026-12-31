# Troubleshooting

First run `dayridge --version` and `dayridge render fuji check.png` in a
writable directory. If the PNG opens, focus on the desktop or collection
settings below.

| Symptom | What to check |
| --- | --- |
| `dayridge: command not found` | Check `~/.local/bin` or `~/.cargo/bin` on `PATH`. |
| Missing library or glibc version | Install the [runtime packages](Installation.md) or build locally. |
| Fuji works but `anse` fails on v0.1.0 | Check SVG support in GdkPixbuf. Current source builds draw Anse with Cairo. |
| Sunlight looks wrong | Check your time zone. For exact lighting pass `--at` with an offset and `--location` with decimal degrees, latitude first. |
| Cannot open the output | The directory must already exist and be writable. Use a filename ending in `.png`. |
| `choose` fails | Verify `XDG_SESSION_TYPE`, run inside the session, check `xwallpaper` or `awww query`, and make sure `~/wallpaper.png` can be updated. |
| `restore` reports no saved wallpaper | Apply a shared image with `choose` first. |
| No previous layout | Use `--remember` when changing an existing saved layout. External edits to the saved files invalidate undo. |
| Wallpaper folder changed | Match the config's folder string exactly, including any literal `~`. Check `DAYRIDGE_CONFIG` and `DOTFILES_PREFERENCES`. |
| The picture stays still | A command renders one frame. [Schedule the next frame](Automation.md) from your desktop shell. |

When reporting a problem, include the command, Dayridge version, desktop
session and error text. Remove personal paths, coordinates and image names
from logs and status JSON.

[Wiki home](README.md)
