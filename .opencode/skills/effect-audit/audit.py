"""Compare the compiled scene defaults with one CLI override at a time."""
import argparse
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
  "cloud-shadow": ["summer", "autumn"],
  "occlusion": ["dawn", "autumn", "winter"],
  "aurora": ["active", "winter"],
  "moon-halo": ["cloudy"],
  "silver-snow": ["winter"],
}


def run(*args, **kwargs):
  return subprocess.check_output(args, timeout=600, **kwargs)


def compare(on, off):
  # Collapse absolute RGB errors to each pixel's largest channel error.
  errors = run("magick", on, off, "-compose", "difference", "-composite",
               "-channel", "RGB", "-separate", "+channel", "-evaluate-sequence",
               "max", "-depth", "8", "gray:-")
  return {
    "changed_pixels": len(errors) - errors.count(0),
    "mean_max_channel": round(sum(errors) / len(errors), 6),
    "peak_channel": max(errors),
  }


def audit(args, tmp):
  defaults = json.loads(Path("effects/scenes.json").read_text())
  target = Path("target").resolve()
  run("cargo", "build", "--release", "--locked", "--offline", "--target-dir", target)
  binary = target / "release/dayridge"
  env = dict(os.environ, HOME=str(tmp), XDG_CACHE_HOME=str(tmp / "cache"),
             XDG_CONFIG_HOME=str(tmp / "config"), XDG_DATA_HOME=str(tmp / "data"))
  scenes = run(binary, "scenes", env=env).decode().splitlines()
  if set(args.scene) - set(scenes):
    raise ValueError("Unknown scene; use IDs from dayridge scenes")
  args.output.mkdir(parents=True)
  matrix = {}
  for scene in args.scene or scenes:
    matrix[scene] = {}
    folder = args.output / scene
    folder.mkdir()
    for effect in args.effect or PROBES:
      samples = {}
      enabled = effect in defaults[scene]
      for case in PROBES[effect]:
        at, weather = CASES[case]
        base = folder / f"{case}.png"
        variant = folder / f"{case}-toggle-{effect}.png"
        flag = "--disable-effect" if enabled else "--enable-effect"
        for path, options in [(base, []), (variant, [flag, effect])]:
          if not path.exists():
            run(binary, "render", scene, path, "--size", args.size, "--at", at,
                "--location", "45,0", "--weather", weather, "--season", at[:10],
                *options, env=env)
        samples[case] = compare(base, variant)
        if not samples[case]["changed_pixels"]:
          variant.unlink()
      matrix[scene][effect] = {"samples": samples, "enabled": enabled,
                               "impact": "unreviewed", "decision": "retain", "reason": ""}
  report = {"size": args.size, "location": "45,0", "cases": CASES, "scenes": matrix}
  (args.output / "matrix.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
  parser = argparse.ArgumentParser(description=__doc__)
  parser.add_argument("output", type=Path, help="new directory")
  parser.add_argument("--scene", action="append", default=[])
  parser.add_argument("--effect", action="append", choices=PROBES)
  parser.add_argument("--size", default="960x540")
  with tempfile.TemporaryDirectory() as directory:
    audit(parser.parse_args(), Path(directory))
