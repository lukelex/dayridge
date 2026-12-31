# 4. Use your own photos

For a single shuffle, point at a folder containing at least two images:

```sh
dayridge random "$HOME/Pictures/Wallpapers" --remember
```

Dayridge scans subdirectories, prefers images close to the display's shape
and resolution, and skips a byte-for-byte copy of the current wallpaper.

## Remember a folder

Create `$XDG_CONFIG_HOME/dayridge/config.json` (normally
`~/.config/dayridge/config.json`) with this content:

```json
{
  "wallpaper": {
    "folder": "~/Pictures/Wallpapers",
    "startupMode": "random"
  }
}
```

`DAYRIDGE_CONFIG` can point to another file. It takes precedence over
`DOTFILES_PREFERENCES`, a compatibility setting, then the default config.
`dayridge startup` picks a random image with the mode above. Set the mode
to `restore` to reapply your layout instead. You decide when to call it.

## Pick favorites

Collection edits take the **exact folder string from the config**. Quoting
the tilde here keeps the shell from expanding it. This check prevents an
old picker window from modifying a different collection.

```sh
folder='~/Pictures/Wallpapers'
dayridge browse "$folder"
dayridge favorite "$folder" "$HOME/Pictures/Wallpapers/lake.jpg"
dayridge favoritesOnly "$folder" 1
dayridge random --collection "$folder" --remember
```

Replace `lake.jpg` with a real file. `favorite` and `exclude` toggle one
image. Add several favorites so shuffle has an alternative. Use
`dayridge favoritesOnly "$folder" 0` to undo the filter.
`--collection` applies those filters and tracks repeats. A plain folder
shuffle scans the directory directly.

## Take a local copy

For a folder on a mounted drive, enable an offline mirror and set a 1 GiB
limit before copying:

```sh
dayridge enabled "$folder" 1
dayridge limit "$folder" 1024
dayridge sync "$folder"
dayridge browse "$folder" offline
dayridge status
```

Check `mirror` in the status JSON for its local file URI. Pass that URI
as the folder argument to `dayridge random` with `--collection "$folder"`.
Run `sync` again to refresh the copy. The mirror and per-folder settings
live under `$XDG_DATA_HOME/wallpaper-mirror`; display copies and layout
history live under `$XDG_DATA_HOME/wallpaper-displays`. The default data
root is `~/.local/share`.

**Next:** [Automate daylight](Automation.md) · [Wiki home](README.md)
