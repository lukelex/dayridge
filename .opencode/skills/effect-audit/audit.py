"""Save side-by-side renders: scene default on the left, one effect toggled on the right."""
import argparse
import filecmp
import json
import os
from pathlib import Path
import subprocess
import tempfile


# UTC, weather. Day 20628 is the active night from terrain.rs.
CASES = {
  "summer": ("2026-06-21T12:00:00Z", "cloud-sun"),
  "autumn": ("2026-10-10T15:00:00Z", "cloud-sun"),
  "dawn": ("2026-03-20T07:00:00Z", "sun"),
  "winter": ("2026-01-03T00:00:00Z", "moon"),
  "cloudy": ("2026-01-03T00:00:00Z", "cloud-moon"),
  "active": ("2026-06-24T00:00:00Z", "moon"),
}

PROBES = {
  "enhanced-lighting": ["dawn", "summer", "autumn"],
  "cloud-shadow": ["summer", "autumn"],
  "occlusion": ["dawn", "autumn", "winter"],
  "aurora": ["active", "winter"],
  "moon-halo": ["cloudy"],
  "silver-snow": ["winter"],
}


def run(*args, **kwargs):
  return subprocess.check_output(args, timeout=600, **kwargs)


def audit(args, tmp):
  defaults = json.loads(Path("effects/scenes.json").read_text())
  unknown = set(args.scene) - defaults.keys()
  if unknown:
    raise SystemExit("Unknown scene: " + ", ".join(sorted(unknown)))
  target = Path("target").resolve()
  run("cargo", "build", "--release", "--locked", "--offline", "--target-dir", target)
  binary = target / "release/dayridge"
  env = dict(os.environ, HOME=str(tmp), XDG_CACHE_HOME=str(tmp / "cache"),
             XDG_CONFIG_HOME=str(tmp / "config"), XDG_DATA_HOME=str(tmp / "data"))
  scenes = run(binary, "scenes", env=env).decode().splitlines()
  args.output.mkdir(parents=True)
  for scene in scenes:
    if not args.all and scene not in args.scene:
      continue
    for case, (at, weather) in CASES.items():
      effects = [e for e, cases in PROBES.items() if case in cases and (not args.effect or e in args.effect)]
      if not effects:
        continue
      options = ["--size", args.size, "--at", at, "--location", "45,0",
                 "--weather", weather, "--season", args.season or at[:10]]
      base = tmp / "default.png"
      variant = tmp / "variant.png"
      run(binary, "render", scene, base, *options, env=env)
      for effect in effects:
        toggle = "disable" if effect == "enhanced-lighting" or effect in defaults[scene] else "enable"
        run(binary, "render", scene, variant, *options, f"--{toggle}-effect", effect, env=env)
        if filecmp.cmp(base, variant, shallow=False):
          print(f"{scene} {case} {effect}: identical")
          continue
        pair = args.output / f"{scene}-{case}-{toggle}-{effect}.png"
        run("magick", base, variant, "+append", pair)
        print(pair)


if __name__ == "__main__":
  parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
  parser.add_argument("output", type=Path, help="new directory")
  scope = parser.add_mutually_exclusive_group(required=True)
  scope.add_argument("--scene", action="append", default=[], help="scene ID; repeat to compare several")
  scope.add_argument("--all", action="store_true", help="review the entire gallery")
  parser.add_argument("--effect", action="append", choices=PROBES)
  parser.add_argument("--size", default="960x540")
  parser.add_argument("--season", help="override the landscape date (YYYY-MM-DD) without moving the sun or moon")
  with tempfile.TemporaryDirectory() as directory:
    audit(parser.parse_args(), Path(directory))
