# Dayridge history

Dayridge began in [lukelex/dotfiles](https://github.com/lukelex/dotfiles).
The import follows the Bash wallpaper helper through the Python implementation
and the move to Rust. It ends at dotfiles `master` revision
`7857b0037adfc7a938827bc2cbd269119d0415dd`, which became Dayridge
`49c9feb9e8f4960ba1a13e93b8025e9676ff81bd`.

## Reproducing the import

In a fresh, independent, single-branch clone of dotfiles at the source
revision with no tags, run git-filter-repo 2.47.0:

```sh
# Locate the original module before the standalone project renamed it.
src=linux/config/quickshell/backend/src
module=$(git ls-tree -d --name-only HEAD "$src/" | grep '/wallpaper_')
test -n "$module" && git cat-file -e "HEAD:$module.rs" || exit 1
git filter-repo \
  --path linux/bin/u_change_wallpaper \
  --path linux/scripts/change_wallpaper \
  --path linux/scripts/wallpaper \
  --path linux/config/system-settings/wallpaper.py \
  --path linux/config/system-settings/wallpaper-mirror.py \
  --path "$module.rs" \
  --path "$module/" \
  --path linux/config/quickshell/backend/src/bin/qs-wallpaper.rs \
  --path linux/config/quickshell/backend/tests/daylight-performance.md \
  --path-rename linux/config/quickshell/backend/: \
  --path-rename linux/config/system-settings/:legacy/python/ \
  --path-rename linux/scripts/:legacy/scripts/ \
  --path-rename linux/bin/:legacy/bin/
```

The filter retained 64 commits. For every pair in the generated commit map
with a surviving revision, the mapped paths, modes, blob IDs, author and
committer identities, timestamps and commit message matched the source.
`git fsck --full` passed. Mixed commits retain only the paths above.
The Quickshell login wrapper was removed after import.

## Performance baseline

The fixed dotfiles reference `c812e664f5d8f8e9c5ca2abc34ba3b4489938341`
maps to `18705f6a85f5ac097020e30f205542fb7dae5a89` here. The filtered
revision alone cannot build the original benchmark: the Cargo package,
shared backend modules and QML timer definitions live in dotfiles.
Keep using the original full dotfiles revision for that comparison.
