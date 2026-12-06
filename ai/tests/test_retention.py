"""Retention keeps the newest generations, pinned ones and every generation's record; it never touches champions."""

from __future__ import annotations

import shutil
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path, PureWindowsPath

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from cantrip_ai import retention  # noqa: E402


class RetentionTest(unittest.TestCase):
    def test_keeps_the_newest_and_the_pinned(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for n in range(12):
                g = root / f"gen{n}"
                (g / "selfplay").mkdir(parents=True)
                (g / "selfplay" / "a.shard.zst").write_bytes(b"x")
                (g / "README.md").write_text("r")
                (g / "generation.json").write_text("{}")
                (root / "models" / f"gen{n}").mkdir(parents=True)
            (root / "gen2" / "PINNED").write_text("")
            (root / "champions" / "gen1").mkdir(parents=True)
            (root / "other").mkdir()

            self.assertTrue(retention.retire(root, keep=8, dry_run=True, log=lambda *_: None))
            self.assertTrue((root / "gen1" / "selfplay").exists(), "a dry run deletes nothing")

            retention.retire(root, keep=8, pins={"gen3"}, log=lambda *_: None)
            for n in range(12):
                g = root / f"gen{n}"
                kept = n >= 4 or n in (0, 2, 3)
                self.assertEqual((g / "selfplay").exists(), kept, g)
                self.assertEqual((root / "models" / g.name).exists(), kept, g)
                self.assertTrue((g / "README.md").exists() and (g / "generation.json").exists(), g)
                self.assertEqual((g / "RETIRED").exists(), not kept, g)
            self.assertTrue((root / "champions" / "gen1").exists())
            self.assertTrue((root / "other").exists())
            self.assertFalse((root / "models" / "RETIRED").exists(), "the marker is a generation's, never models/'s")
            self.assertEqual(retention.retire(root, keep=8, pins={"gen3"}, log=lambda *_: None), [], "a second pass has nothing left")

    def line(self, root: Path) -> Path:
        """Twelve generations, each with its self-play, a file of its own, its record and its model."""
        for n in range(12):
            g = root / f"gen{n}"
            (g / "selfplay").mkdir(parents=True)
            for k in range(3):
                (g / "selfplay" / f"{k}.shard.zst").write_bytes(b"x")
            (g / "metrics.json").write_text("{}")
            (g / "README.md").write_text("r")
            (g / "generation.json").write_text("{}")
            (root / "models" / g.name / "train").mkdir(parents=True)
            (root / "models" / g.name / "manifest.json").write_text("{}")
        return root

    def state(self, root: Path) -> list[str]:
        """Every path under the root (a marker by its name: its text has the time)."""
        return sorted(str(p.relative_to(root)) for p in root.rglob("*"))

    def test_a_retirement_killed_at_any_point_leaves_a_marker_or_the_work_and_a_rerun_finishes_it(self):
        # Issue #3835. Killed before any step of retire - each marker written, each deletion, and inside a directory's
        # deletion - no generation has lost data without its RETIRED marker, and the next run ends as one run would.
        with tempfile.TemporaryDirectory() as tmp:
            root = self.line(Path(tmp))
            retention.retire(root, keep=8, log=lambda *_: None)
            once = self.state(root)
            self.assertEqual([n for n in range(12) if (root / f"gen{n}" / "RETIRED").exists()], [1, 2, 3])
        steps = 3 * 4  # gen1..gen3 (gen0 pinned): a marker, then the self-play, metrics.json and the model
        real_rmtree, real_unlink, real_write = shutil.rmtree, Path.unlink, Path.write_text
        for kill in range(1, steps + 1):
            with self.subTest(kill=kill), tempfile.TemporaryDirectory() as tmp:
                root = self.line(Path(tmp))
                count = [0]

                def step():
                    count[0] += 1
                    if count[0] == kill:
                        raise KeyboardInterrupt

                def rmtree(path, *a, **k):
                    files = sorted(f for f in Path(path).rglob("*") if f.is_file())
                    if files:
                        real_unlink(files[0])  # partway through the directory, then killed
                    step()
                    real_rmtree(path, *a, **k)

                def unlink(self_, *a, **k):
                    step()
                    real_unlink(self_, *a, **k)

                def write_text(self_, *a, **k):
                    if self_.name == "RETIRED":
                        step()
                    return real_write(self_, *a, **k)

                with unittest.mock.patch.object(retention.shutil, "rmtree", rmtree), \
                        unittest.mock.patch.object(Path, "unlink", unlink), \
                        unittest.mock.patch.object(Path, "write_text", write_text), \
                        self.assertRaises(KeyboardInterrupt):
                    retention.retire(root, keep=8, log=lambda *_: None)
                for n in range(12):
                    lost = [p for p in self.line_paths(root, n) if not p.exists()]
                    if lost:
                        self.assertTrue((root / f"gen{n}" / "RETIRED").exists(), f"gen{n} lost {lost} with no marker")
                retention.retire(root, keep=8, log=lambda *_: None)
                self.assertEqual(self.state(root), once, "the next run finishes what was left")

    def line_paths(self, root: Path, n: int) -> list[Path]:
        """What `line` gives generation n that retention deletes, every file of it."""
        g = root / f"gen{n}"
        return [*(g / "selfplay" / f"{k}.shard.zst" for k in range(3)), g / "metrics.json",
                root / "models" / g.name / "manifest.json"]

    def test_a_retirement_records_each_path_once_by_its_name_under_the_root(self):
        # Issue #3842: what a run cut short recorded, and what the next run deletes, are one list, each path once -
        # whether the root is a drive or a UNC share, and whichever separators its paths were written with.
        unc = PureWindowsPath(r"\\server\share\ai-data")
        first = retention.recorded(unc, [unc / "gen1" / "selfplay", unc / "models" / "gen1", unc / "gen2" / "selfplay"])
        self.assertEqual(first, ["gen1/selfplay", "gen2/selfplay", "models/gen1"])
        then = [PureWindowsPath("//server/share/ai-data/gen2/selfplay"), PureWindowsPath(r"\\SERVER\Share\ai-data\models\gen2"),
                PureWindowsPath(r"\\server\share\ai-data\builds\e1")]
        self.assertEqual(retention.recorded(unc, then, first),
                         ["builds/e1", "gen1/selfplay", "gen2/selfplay", "models/gen1", "models/gen2"])
        drive = PureWindowsPath(r"Z:\ai-data")
        self.assertEqual(retention.recorded(drive, [PureWindowsPath("z:/AI-data/gen1/selfplay")], first), first,
                         "the same root reached by a drive")
        long = PureWindowsPath(r"\\?\UNC\server\share\ai-data")
        self.assertEqual(retention.recorded(long, [long / "gen1" / "selfplay"]), ["gen1/selfplay"])
        self.assertEqual(retention.recorded(unc, [], first), first, "nothing left to delete: the record as it was")

    def test_a_plan_made_and_recorded_first_is_retired_as_it_is(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = self.line(Path(tmp))
            retiring = retention.plan_retirement(root, 8, set())
            self.assertEqual([g.name for g, _ in retiring], ["gen1", "gen2", "gen3"])
            (root / "gen3" / "late.json").write_text("{}")  # made after the plan: not in it, so not deleted
            deleted = retention.retire(root, keep=8, log=lambda *_: None, retiring=retiring)
            self.assertEqual(deleted, [p for _, doomed in retiring for p in doomed])
            self.assertEqual([p for p in deleted if p.exists()], [])
            self.assertTrue((root / "gen3" / "late.json").exists())
            self.assertEqual([n for n in range(12) if (root / f"gen{n}" / "RETIRED").exists()], [1, 2, 3])

    def test_a_root_left_by_retention_before_the_fix_is_left_as_it_is(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = self.line(Path(tmp))
            # gen1: killed after its last deletion, before its marker - nothing left to delete, no marker. gen2: killed
            # between its directory and its model. And the stray models/RETIRED every retirement of a model wrote.
            for n in (1, 2):
                shutil.rmtree(root / f"gen{n}" / "selfplay")
                (root / f"gen{n}" / "metrics.json").unlink()
            shutil.rmtree(root / "models" / "gen1")
            (root / "models" / "RETIRED").write_text("retired then: data and model deleted, kept the last 8 generations\n")
            self.assertEqual([g.name for g, _ in retention.plan_retirement(root, 8, set())], ["gen2", "gen3"])
            retention.retire(root, keep=8, log=lambda *_: None)
            # gen1 had nothing to delete: nothing is claimed of it (no marker it cannot vouch for), nothing written.
            self.assertEqual(sorted(p.name for p in (root / "gen1").iterdir()), ["README.md", "generation.json"])
            # gen2's model was still there: deleted now, and the generation marked.
            self.assertFalse((root / "models" / "gen2").exists())
            self.assertTrue((root / "gen2" / "RETIRED").exists())
            self.assertTrue((root / "gen3" / "RETIRED").exists())
            # The stray marker is left as it was: nothing reads it.
            self.assertEqual((root / "models" / "RETIRED").read_text(),
                             "retired then: data and model deleted, kept the last 8 generations\n")


if __name__ == "__main__":
    unittest.main()
