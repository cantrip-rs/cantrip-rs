"""Retention of the expert-iteration loop's generations (docs/ai-player-plan.md, "Phase 4").

    python -m cantrip_ai.retention --root ../../ai-data [--keep 8] [--pin gen3 ...] [--dry-run]

A generation is a directory `genN` under the root (its self-play data, its README and `generation.json`) and its
model, `models/genN`. The newest `--keep` generations are kept whole. An older one is retired: its data and its model
are deleted, its README and `generation.json` stay (what it was, and what its gate said), and a `RETIRED` file says
when, written before the first deletion: a retirement killed partway leaves the marker and data still to delete, which
the next run deletes (writing the marker again). A generation is pinned, and never retired, when its directory holds a
`PINNED` file or it is named by `--pin`; gen0 (the tactical bot's games, the imitation data everything started from) is
always pinned. Champions are frozen copies under `champions/`, which retention never touches, so a champion's model
outlives its generation. (Retention before issue #3835 also wrote a stray `models/RETIRED` whenever it deleted a model;
nothing reads it, and it is left where it is.)
"""

from __future__ import annotations

import argparse
import re
import shutil
import time
from pathlib import Path, PurePath

GENERATION = re.compile(r"^gen(\d+)$")
KEPT_FILES = ("README.md", "generation.json", "PINNED", "RETIRED")
ALWAYS_PINNED = ("gen0",)


def generations(root: Path) -> list[tuple[int, Path]]:
    """The generations under `root`, oldest first."""
    found = []
    for p in root.iterdir() if root.exists() else []:
        m = GENERATION.match(p.name)
        if m and p.is_dir():
            found.append((int(m.group(1)), p))
    return sorted(found)


def pinned(path: Path, pins: set[str]) -> bool:
    return path.name in pins or path.name in ALWAYS_PINNED or (path / "PINNED").exists()


def plan_retirement(root: Path, keep: int, pins: set[str]) -> list[tuple[Path, list[Path]]]:
    """The generations retention would retire now, oldest first, each with what it would delete: every path of the
    generation's directory but its record, and its model. A generation with nothing left to delete is not among them
    (retired already, or never given any data)."""
    gens = generations(root)
    old = gens[: max(len(gens) - keep, 0)]
    retiring: list[tuple[Path, list[Path]]] = []
    for _, g in old:
        if pinned(g, pins):
            continue
        doomed = sorted(p for p in g.iterdir() if p.name not in KEPT_FILES)
        model = root / "models" / g.name
        if model.exists():
            doomed.append(model)
        if doomed:
            retiring.append((g, doomed))
    return retiring


def plan(root: Path, keep: int, pins: set[str]) -> list[Path]:
    """What retention would delete: every path of a retired generation but its record, and its model."""
    return [p for _, doomed in plan_retirement(root, keep, pins) for p in doomed]


def recorded(root: PurePath, paths, earlier=()) -> list[str]:
    """What a retirement deletes, as its record keeps it: each path by its name under `root`, '/'-separated, so a path
    is one entry however the root was reached (a drive, a UNC share, either separator); with `earlier`, the entries an
    earlier run of the same retirement recorded before it was cut short (issue #3842), each path once."""
    return sorted({*earlier, *(p.relative_to(root).as_posix() for p in paths)})


def retire(root: Path, keep: int = 8, pins: set[str] | None = None, dry_run: bool = False, log=print,
           retiring: list[tuple[Path, list[Path]]] | None = None) -> list[Path]:
    """Retires the generations `plan_retirement` names (or `retiring`, a plan of it the caller made and recorded before
    this, issue #3842). Each one's `RETIRED` marker is written in its own directory before the first of its paths is
    deleted (issue #3835), so a kill at any point leaves no generation with data deleted and no marker saying so; one
    killed partway still has data left, which the next run plans, deletes, and writes the marker for again."""
    root = Path(root)
    pins = set(pins or ())
    deleted: list[Path] = []
    for g, doomed in plan_retirement(root, keep, pins) if retiring is None else retiring:
        if not dry_run:
            (g / "RETIRED").write_text(f"retired {time.strftime('%Y-%m-%d %H:%M:%S')}: data and model deleted, kept the last {keep} generations\n")
        for p in doomed:
            log(f"{'would delete' if dry_run else 'deleting'} {p}")
            if dry_run:
                continue
            if p.is_dir() and not p.is_symlink():
                shutil.rmtree(p)
            else:
                p.unlink()
        deleted += doomed
    return deleted


def main(argv=None):
    a = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    a.add_argument("--root", required=True, help="the ai-data directory")
    a.add_argument("--keep", type=int, default=8)
    a.add_argument("--pin", nargs="*", default=[], help="generations never retired (gen0 always is)")
    a.add_argument("--dry-run", action="store_true")
    args = a.parse_args(argv)
    doomed = retire(Path(args.root), args.keep, set(args.pin), args.dry_run)
    print(f"{len(doomed)} path(s) {'to delete' if args.dry_run else 'deleted'}")


if __name__ == "__main__":
    main()
