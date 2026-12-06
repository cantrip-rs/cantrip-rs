"""The generation driver's plan (a dry run on a temp root), its window and its reading of a gate."""

from __future__ import annotations

import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from cantrip_ai import generation, status  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent))
import quiet  # noqa: E402,F401 (no notification leaves a test, no test reads this repository's engine)


@contextlib.contextmanager
def pool_of(tmp: Path, *machines: dict):
    """A worker manager's pool of these machines (docs/workers.md), in a directory of its own, for the block: the
    driver asks the real `cantrip-workers` of it. Yields the directory."""
    import os  # noqa: PLC0415

    with tempfile.TemporaryDirectory() as home:  # apart from `tmp`, which may be the generation root
        home = Path(home)
        (home / "pool.json").write_text(json.dumps(dict(key="k", machines=list(machines))), encoding="utf-8")
        with unittest.mock.patch.dict(os.environ, {"CANTRIP_WORKERS_HOME": str(home), "CANTRIP_WORKERS_NO_DAEMON": "1"}):
            os.environ.pop("CANTRIP_WORKERS_CLI", None)
            yield home

GATE = """
SPRT verdict after 412 games: LLR 2.951 (232 to 180, 0 drawn).

neural@64 beat neural@64 240 to 188, 2 drawn (56.1 % +/- 4.7 %).
430 games in 3600.0s (0 games/s), 14.0 turns a game; whoever played first won 53.0 %.
SPRT (H0 50 %, H1 55 %, alpha = beta = 0.05, bounds +/-2.944): LLR 3.120 after 430 games; H1 accepted, neural@64 is the better at game 412 (LLR 2.951; games already in play finished after).
"""


# A gate by pair, as BotLab prints it (Tally.WritePaired) after the unpaired lines.
PAIRED_GATE = """
Paired SPRT verdict after 2950 pairs: LLR 2.951 (pairs 12 / 30 / 2850 / 40 / 18).

neural:decklist@64 beat neural:decklist@64 3060 to 2927, 13 drawn (51.1 % +/- 1.3 %).
6000 games in 5,196.3s (1 games/s), 16.5 turns a game; whoever played first won 52.2 %.

Pairs by neural:decklist@64's points in a pair (0 / 0.5 / 1 / 1.5 / 2): 12 / 30 / 2900 / 40 / 18; 3000 pairs, 0 incomplete; 96.7 % split 1-1.
Paired: neural:decklist@64 scored 50.6 % +/- 0.3 % by pair (95 %, pentanomial); the pairing's variance is 0.07 of the unpaired.
Paired SPRT (pentanomial GSPRT, H0 50.0 %, H1 52.0 %, alpha = 0.05, beta = 0.05, bounds -2.944/2.944): LLR 3.012 after 3000 pairs; H1 accepted, neural:decklist@64 is the better at pair 2950 (LLR 2.951; games already in play finished after).
"""

# A real BotLab duel's paired lines (the tactical bot against itself on three decks, true duplicate pairs, an
# interval stop from 5 pairs; BotLab's own output, 2026-11-13).
INTERVAL_GATE = """
Interval stop after 19 pairs: 34.2 % +/- 14.7 % (pairs 8 / 0 / 9 / 0 / 2).

tactical beat tactical 13 to 26 (33.3 % +/- 14.8 %).
39 games in 26.3s (1 games/s), 18.2 turns a game; whoever played first won 53.8 %.

Pairs by tactical's points in a pair (0 / 0.5 / 1 / 1.5 / 2): 8 / 0 / 9 / 0 / 2; 19 pairs, 1 incomplete; 47.4 % split 1-1.
Paired: tactical scored 34.2 % +/- 14.7 % by pair (95 %, pentanomial); the pairing's variance is 0.95 of the unpaired.
Interval stop (the paired 1.96-sigma interval excludes 50 %, from 5 pairs): stopped at pair 19, tactical behind (34.2 % +/- 14.7 %; games already in play finished after).
"""


def decks_in(tmp: Path) -> Path:
    d = tmp / "decks"
    d.mkdir()
    for name, players in (("aggro", 21), ("control", 19)):
        (d / f"{name}.txt").write_text(f"// {name} ({players} players, 5-0)\n60 Island\n")
    return d


def root_with(tmp: Path, gens=(1, 2), finished=True) -> Path:
    (tmp / "models" / "gen0").mkdir(parents=True)
    (tmp / "models" / "gen0" / "manifest.json").write_text("{}")
    for pairing in ("matchup", "rw-mirror"):
        (tmp / "gen0" / pairing).mkdir(parents=True)
        (tmp / "gen0" / pairing / "a.shard.zst").write_bytes(b"x")
    for n in gens:
        (tmp / f"gen{n}" / "selfplay").mkdir(parents=True)
        (tmp / f"gen{n}" / "selfplay" / "a.shard.zst").write_bytes(b"x")
        record = dict(generation=n, started="then", stages={})
        if finished:
            record["finished"] = "then"
        (tmp / f"gen{n}" / "generation.json").write_text(json.dumps(record))
    return tmp


class GenerationTest(unittest.TestCase):
    def test_window_weights_the_newest_most(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=range(1, 12))
            w = generation.window(root, 11, 8, 0.5, 0.2)
            self.assertEqual([(d.parent.name, x) for d, x in w[:2]], [("gen11", 1.0), ("gen10", 0.5)])
            self.assertEqual(len([d for d, _ in w if d.name == "selfplay"]), 8)
            self.assertEqual([d.name for d, x in w if x == 0.2], ["matchup", "rw-mirror"])

    def test_reads_a_gate(self):
        g = generation.parse_gate(GATE)
        self.assertEqual((g["wins"], g["losses"], g["draws"], g["games"]), (240, 188, 2, 430))
        self.assertAlmostEqual(g["share"], 0.561)
        self.assertEqual((g["verdict"], g["stopped_at"]), ("H1", 412))
        self.assertTrue(generation.accepted(g, "sprt"))
        self.assertTrue(generation.accepted(g, "ahead"))
        h0 = generation.parse_gate(GATE.replace("H1 accepted, neural@64 is the better", "H0 accepted, neural@64 is not the better by 55%"))
        self.assertFalse(generation.accepted(h0, "sprt"))
        # gen2 of the templates line: 51.1% +/- 1.3% over 6,000, no verdict at H1 52%. Only `above-half` keeps it.
        gen2 = dict(g, share=0.5111, margin=0.013, verdict="none")
        self.assertEqual([generation.accepted(gen2, r) for r in ("sprt", "ahead", "above-half")], [False, False, True])
        self.assertFalse(generation.accepted(dict(gen2, wins=200, losses=200), "above-half"), "exactly a half is no win")

    def test_reads_a_gate_by_pair(self):
        g = generation.parse_gate(PAIRED_GATE)
        self.assertEqual((g["wins"], g["losses"], g["draws"]), (3060, 2927, 13), "the unpaired line reads as before")
        self.assertEqual((g["pentanomial"], g["pairs"], g["incomplete"]), ([12, 30, 2900, 40, 18], 3000, 0))
        self.assertAlmostEqual(g["split"], 2900 / 3000)
        self.assertAlmostEqual(g["paired_share"], 0.506)
        self.assertAlmostEqual(g["paired_margin"], 0.003)
        self.assertEqual((g["paired_llr"], g["paired_verdict"], g["paired_stopped_at"]), (3.012, "H1", 2950))
        self.assertEqual((g["verdict"], g["llr"]), ("none", None), "no unpaired SPRT was run")
        self.assertIsNone(g["interval_stop"])
        self.assertEqual([generation.accepted(g, r) for r in generation.RULES], [False, True, False, True, True])
        h0 = generation.parse_gate(PAIRED_GATE.replace("H1 accepted, neural:decklist@64 is the better", "H0 accepted, neural:decklist@64 is not the better by 52.0 %"))
        self.assertEqual(h0["paired_verdict"], "H0")
        self.assertFalse(generation.accepted(h0, "sprt-paired"))
        no_verdict = generation.parse_gate(PAIRED_GATE.replace("H1 accepted, neural:decklist@64 is the better at pair 2950 (LLR 2.951; games already in play finished after).", "no verdict within the games played."))
        self.assertEqual((no_verdict["paired_verdict"], no_verdict["paired_stopped_at"]), ("none", None))

    def test_above_half_reads_the_paired_share_and_always_promotes(self):
        g = generation.parse_gate(INTERVAL_GATE)
        self.assertEqual((g["pentanomial"], g["pairs"], g["incomplete"]), ([8, 0, 9, 0, 2], 19, 1))
        self.assertEqual((g["interval_stopped_at"], g["interval_way"]), (19, "behind"))
        self.assertFalse(generation.accepted(g, "above-half"))
        self.assertTrue(generation.accepted(g, "always"))
        # The pairs decide above-half where there are some, the games' wins and losses in an older log; each from the
        # counts, not a rounded share.
        self.assertFalse(generation.accepted(dict(g, share=0.52, wins=30, losses=10, pentanomial=[1, 0, 98, 0, 0]), "above-half"))
        self.assertTrue(generation.accepted(dict(g, share=0.49, wins=10, losses=30, pentanomial=[0, 0, 98, 0, 1]), "above-half"))
        self.assertTrue(generation.accepted(dict(g, share=0.52, wins=27, losses=26, pentanomial=None, paired_share=None), "above-half"))
        # 2999 split pairs and one won: the share prints as 50.0 % and is above a half; one lost, below; none, no win.
        split = dict(g, pentanomial=[0, 0, 2999, 0, 1], paired_share=0.500)
        self.assertTrue(generation.accepted(split, "above-half"))
        self.assertFalse(generation.accepted(dict(split, pentanomial=[1, 0, 2999, 0, 0]), "above-half"))
        self.assertFalse(generation.accepted(dict(split, pentanomial=[0, 1, 2998, 1, 0]), "above-half"))
        self.assertTrue(generation.accepted(dict(split, pentanomial=[0, 1, 2997, 2, 0]), "above-half"))
        # A gate that was never played (--accept always without --gate-measure) promotes under always alone.
        self.assertTrue(generation.accepted(dict(skipped="--accept always"), "always"))
        self.assertFalse(generation.accepted(dict(skipped="--accept always"), "sprt-paired"))

    def test_the_held_out_set_is_chosen_once_and_left_out_of_every_window(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1, 2))
            selfplay = root / "gen2" / "selfplay"
            (selfplay / "a.shard.zst").unlink()
            for lane in range(3):
                for k, games in enumerate((100, 40)):
                    (selfplay / f"selfplay-l{lane}-1-2-{k:05}.shard.zst").write_text(str(games))
            dest = root / "heldout"
            out = generation.designate_heldout(selfplay, dest, 250, 2, False, log=lambda *_: None,
                                               count=lambda p: int(p.read_text()))
            # Each lane's full first shard before any lane's second: 100 + 100 + 100 games.
            self.assertEqual((out["games"], out["shards"]), (300, 3))
            self.assertEqual(sorted(p.name for p in dest.glob("*.shard.zst")),
                             [f"selfplay-l{lane}-1-2-00000.shard.zst" for lane in range(3)])
            self.assertEqual(len(list(selfplay.glob("*.shard.zst"))), 3, "moved, not copied")
            record = json.loads((dest / generation.HELDOUT_RECORD).read_text())
            self.assertEqual((record["generation"], record["games"]), (2, 300))
            with self.assertRaises(SystemExit):  # chosen once
                generation.designate_heldout(selfplay, dest, 10, 2, False, log=lambda *_: None, count=lambda p: 1)
            # A held-out directory that is a window directory (chosen by hand) is never trained on.
            w = generation.window(root, 2, 8, 0.5, 0.2, exclude=[root / "gen1" / "selfplay"])
            self.assertEqual([d.parent.name for d, _ in w if d.name == "selfplay"], ["gen2"])
            self.assertEqual(len(generation.window(root, 2, 8, 0.5, 0.2, exclude=[dest])), 4)

    def test_the_ladder_is_due_every_nth_promotion_and_kept_under_the_root(self):
        self.assertEqual([generation.ladder_due(k, 2, 3) for k in (1, 2, 4, 6)],
                         [(False, False), (True, False), (True, False), (True, True)])
        self.assertEqual(generation.ladder_due(5, 0, 1), (False, False))
        self.assertEqual(generation.ladder_due(0, 1, 1), (False, False), "a generation that promoted nothing")
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # The promotions are the history's: a generation retrained (rejected, then accepted) is one.
            self.assertEqual(generation.promotions(root, 9), 0)
            for n, ok in ((1, True), (2, False), (3, False), (3, True), (4, True)):
                (root / "champions").mkdir(exist_ok=True)
                generation.history(root, dict(generation=n, accepted=ok))
            self.assertEqual([generation.promotions(root, n) for n in (1, 2, 3, 4)], [1, 1, 2, 3])
            # A labelled variant of a generation (a real history holds "5-mined", "6-v4") is that generation.
            for g in ("5-mined", "5", "6-v4"):
                generation.history(root, dict(generation=g, accepted=True))
            self.assertEqual([generation.promotions(root, n) for n in (4, 5, 6)], [3, 4, 5])
            duel =generation.parse_gate(PAIRED_GATE)
            generation.ladder_record(root, [dict(duel, generation=2, champion="gen2", anchor="gen0", budget="@64")])
            generation.ladder_record(root, [dict(duel, generation=4, champion="gen3", anchor="tactical", budget="@250ms")])
            rows = generation.ladder_rows(root)
            self.assertEqual([(r["generation"], r["anchor"]) for r in rows], [(2, "gen0"), (4, "tactical")])
            table = (root / "ladder.md").read_text()
            self.assertIn("| 4 | gen3 | tactical | @250ms | 6000 | 50.6% +/- 0.3% | 12 / 30 / 2900 / 40 / 18 | 51.1% +/- 1.3% |", table)

    def test_a_dry_run_plans_the_paired_gate_and_the_measurements(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            decks = decks_in(Path(tmp))
            before = sorted(p for p in root.rglob("*"))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", str(decks),
                                 "--mode", "decklist", "--accept", "sprt-paired", "--gate-h1", "0.51",
                                 "--heldout-games", "1000", "--ladder-every", "1", "--ladder-play-every", "1"])
            text = out.getvalue()
            self.assertEqual(sorted(p for p in root.rglob("*")), before, "a dry run writes nothing")
            self.assertRegex(text, r"would move whole shards of \S+gen2[/\\]selfplay holding at least 1000 games to \S+heldout")
            self.assertRegex(text, r"--data \S+gen2[/\\]selfplay:1 ")
            self.assertNotIn("netduel", text, "the network-only duel is no stage")
            self.assertRegex(text, r"cantrip_ai.value_eval --data \S+heldout --every-game --policy --games 1000 .*--checkpoint "
                                   r"gen2=\S+ gen0=\S+ --out \S+heldout-eval.json")
            self.assertRegex(text, r"duel --a neural:decklist@32 --b neural:decklist@32 --model \S+models[/\\]gen2 --model-b \S+champions[/\\]gen0 "
                                   r".*--pairings \S+gen2[/\\]gate-pairings.txt --games 6000 .* --sprt-paired --sprt-h0 0.5 --sprt-h1 0.51 "
                                   r"--sprt-alpha 0.05 --sprt-beta 0.05")
            self.assertNotRegex(text, r"--mirrors")
            # The ladder (a dry run shows a generation that promotes: the first promotion, at the play budget too): gen0
            # is the champion in a dry run, so only the tactical bot is an anchor.
            self.assertIn("gen0 is the champion: no ladder duel against itself", text)
            self.assertRegex(text, r"duel --a neural:decklist@32 --b tactical --model \S+champions[/\\]gen0 .*ladder-tactical-32-pairings.txt")
            self.assertRegex(text, r"duel --a neural:decklist@128 --b tactical --model \S+champions[/\\]gen0 ")

    def test_a_stop_reaches_the_self_play_and_the_distributed_duels(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.request_stop(root, 3, now=True)
            self.assertEqual((root / "gen3" / "selfplay" / "selfplay.stop").read_text().strip(), "now")
            self.assertEqual((root / "gen3" / "dist" / "stop").read_text().strip(), "now")

    def test_a_dry_run_with_workers_plans_the_duels_and_the_judgements_across_the_hosts(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            decks = decks_in(Path(tmp))
            before = sorted(p for p in root.rglob("*"))
            out = io.StringIO()
            with pool_of(Path(tmp), {"name": "w1", "host": "192.0.2.1", "user": "u", "root": "D:/compute", "os": "windows"},
                         {"name": "w2", "host": "192.0.2.2", "user": "u", "root": "/root/compute", "os": "linux"}), \
                    contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--decks-dir", str(decks), "--workers", "all",
                                 "--accept", "above-half", "--gate-early-stop", "--no-mine",
                                 "--ladder-every", "1"])
            text = out.getvalue()
            self.assertEqual(sorted(p for p in root.rglob("*")), before, "a dry run writes nothing")
            # BotLab published for both kinds of worker.
            self.assertRegex(text, r"dotnet publish \S+Cantrip.BotLab.csproj -c Release -r linux-x64 --self-contained")
            self.assertRegex(text, r"dotnet publish \S+Cantrip.BotLab.csproj -c Release -r win-x64 --self-contained")
            # The gate across the hosts, its early stop the driver's (after the duel's own arguments).
            self.assertRegex(text, r"would play gate across this machine and the workers: BotLab duel --a neural@64 .*--games 6000 "
                                   r"--seed 25000000 --interval-z 2.58 .* --interval-stop")
            self.assertRegex(text, r"would play ladder-tactical-64 across this machine and the workers")
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            decks = decks_in(Path(tmp))
            out = io.StringIO()
            with pool_of(Path(tmp), {"name": "w1", "host": "192.0.2.1", "user": "u", "root": "D:/c", "os": "windows"}), \
                    contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--decks-dir", str(decks), "--workers", "w1"])
            self.assertIn("judged by gen0 across this machine and the workers", out.getvalue())

    def test_a_dry_run_of_above_half_with_its_early_stop_and_of_always(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            decks = decks_in(Path(tmp))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--decks-dir", str(decks), "--accept", "above-half",
                                 "--gate-early-stop", "--gate-stop-min-pairs", "200", "--no-mine"])
            self.assertRegex(out.getvalue(), r"duel --a neural@64 .*--pairings .* --interval-stop --interval-z 2.58 --interval-min-pairs 200 "
                                             r"--interval-min-decisive 30")
            # With pair mining (the default) the gate plays all its pairs, the miner's material: no early stop.
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--decks-dir", str(decks), "--accept", "above-half",
                                 "--gate-early-stop"])
            gate = next(line for line in out.getvalue().splitlines() if " duel --a " in line)
            self.assertNotIn("--interval-stop", gate)
            self.assertNotIn("value_eval", out.getvalue(), "no held-out set, no evaluate stage")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--decks-dir", str(decks), "--accept", "always"])
            self.assertIn("not played: --accept always promotes with no gate", out.getvalue())
            self.assertNotIn("duel --a", out.getvalue())
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--decks-dir", str(decks), "--accept", "always", "--gate-measure",
                                 "--gate-pairings", "mirrors"])
            self.assertRegex(out.getvalue(), r"duel --a neural@64 --b neural@64 .*--decks \S+ --ai-prior \S+ --games 6000 ")
            gate = next(line for line in out.getvalue().splitlines() if " duel --a " in line)
            self.assertNotRegex(gate, r"--pairings|--sprt|--interval-stop")

    def test_next_generation_resumes_an_interrupted_one(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1, 2))
            self.assertEqual(generation.next_generation(root), 3)
            (root / "gen3").mkdir()
            (root / "gen3" / "generation.json").write_text(json.dumps(dict(generation=3, stages=dict(build=dict(done=True)))))
            self.assertEqual(generation.next_generation(root), 3, "an interrupted generation is resumed, not skipped")
            (root / "gen3" / "generation.json").write_text(json.dumps(dict(generation=3, stages={}, finished="then")))
            self.assertEqual(generation.next_generation(root), 4)

    def gated_root(self, tmp: Path) -> Path:
        """gen2 trained, exported and gated (its gate finished in the log, not recorded), against the champion gen0,
        bootstrapped (its history row)."""
        root = root_with(tmp, gens=(1,))
        champion = root / "champions" / "gen0"
        (champion / "train").mkdir(parents=True)
        (champion / "train" / "checkpoint.pt").write_bytes(b"x")
        (champion / "manifest.json").write_text("{}")
        (root / "champions" / "current").symlink_to("gen0")
        generation.history(root, generation.bootstrap_entry("then"))
        model = root / "models" / "gen2"
        (model / "train").mkdir(parents=True)
        (model / "train" / "checkpoint.pt").write_bytes(b"x")
        (model / "manifest.json").write_text("{}")
        stages = {n: dict(done=True, seconds=1.0) for n in ("build", "selfplay", "train", "export", "parity")}
        stages["selfplay"].update(games=4, simulations=8, lanes=1, games_per_hour=4.0, samples=40, visit_samples=8,
                                  capped=0, dropped=0, fallbacks=0, first_player=0.5, seeds="1..5")
        stages["train"].update(steps=10, seen=2560, init="gen0", window=[], value_mix=0.0, held_out=dict(value_mse=0.5))
        stages["export"].update(model="models/gen2")
        stages["parity"].update(summary="ok")
        rec = generation.Record(root / "gen2", 2, False)
        rec.data.update(stages=stages, champion="gen0")
        rec.save()
        (root / "gen2" / "logs").mkdir()
        (root / "gen2" / "logs" / "gate.log").write_text(
            "neural@64 against neural@64, 1200 games, rw-aggro vs ub-reanimator, shuffles from 20000001.\n" + GATE +
            "\nneural@64/gen0: the network's 1 answers\nneural@64/gen2: the network's 1 answers\n")
        return root

    def promote_gen2(self, root: Path) -> str:
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            generation.main(["--root", str(root), "--generation", "2", "--no-build", "--decks-dir", "", "--accept", "sprt",
                             "--no-mine"])
        return out.getvalue()

    def test_a_finished_gate_in_the_log_is_recorded_and_promoted(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = self.gated_root(Path(tmp))
            out = self.promote_gen2(root)
            record = json.loads((root / "gen2" / "generation.json").read_text())
            self.assertTrue(record["stages"]["gate"]["done"])
            self.assertEqual((record["stages"]["gate"]["wins"], record["stages"]["gate"]["losses"]), (240, 188))
            self.assertTrue(record["stages"]["promote"]["accepted"])
            self.assertIn("reusing the finished gate", out)
            self.assertEqual((root / "champions" / "current").resolve().name, "gen2")
            self.assertTrue((root / "champions" / "gen2" / "CHAMPION.json").exists())

    def test_a_promotion_run_again_never_leaves_the_champion_half_copied(self):
        with tempfile.TemporaryDirectory() as tmp:
            # A promotion interrupted in its copy by the code before #3811: champions/gen2 half there, gen0 still
            # current. Run again, the copy is replaced by a whole one, renamed into place.
            root = self.gated_root(Path(tmp))
            (root / "champions" / "gen2").mkdir()
            (root / "champions" / "gen2" / "manifest.json").write_text("{}")
            self.promote_gen2(root)
            gen2 = root / "champions" / "gen2"
            self.assertEqual(generation.champion(root), gen2.resolve())
            self.assertEqual(sorted(p.name for p in gen2.iterdir()), ["CHAMPION.json", "manifest.json", "train"])
            self.assertFalse(gen2.with_name("gen2.tmp").exists())
        with tempfile.TemporaryDirectory() as tmp:
            # A promotion that named its copy current and stopped before the stage was recorded: run again, the
            # champion being served is kept as it is, never removed to be copied again.
            root = self.gated_root(Path(tmp))
            shutil.copytree(root / "models" / "gen2", root / "champions" / "gen2")
            (root / "champions" / "gen2" / "CHAMPION.json").write_text("the first run's")
            generation.set_current(root, "gen2")
            with unittest.mock.patch.object(generation, "copy_whole", side_effect=AssertionError("copied again")):
                self.promote_gen2(root)
            self.assertTrue(json.loads((root / "gen2" / "generation.json").read_text())["stages"]["promote"]["accepted"])
            self.assertEqual(generation.champion(root), (root / "champions" / "gen2").resolve())
            self.assertEqual((root / "champions" / "gen2" / "CHAMPION.json").read_text(), "the first run's")

    def bootstrap_root(self, tmp: Path) -> Path:
        """gen0 trained and exported, nothing under champions/."""
        root = root_with(tmp, gens=())
        model = root / "models" / "gen0"
        (model / "model.onnx").write_bytes(b"onnx" * 1000)
        (model / "train").mkdir()
        (model / "train" / "checkpoint.pt").write_bytes(b"pt" * 1000)
        return root

    def test_an_interrupted_bootstrap_leaves_nothing_that_passes_for_the_champion(self):
        # Issue #3811. Killed inside its copy (Ctrl-C after some files): no champions/gen0 at all, only the
        # temporary copy, which the next run removes and copies again.
        copytree = shutil.copytree

        def killed(src, dst, **kw):
            def copy(s, d, **k):
                if Path(s).name == "model.onnx":
                    raise KeyboardInterrupt
                return shutil.copy2(s, d, **k)

            return copytree(src, dst, copy_function=copy, **kw)

        with tempfile.TemporaryDirectory() as tmp:
            root = self.bootstrap_root(Path(tmp))
            model, dest = root / "models" / "gen0", root / "champions" / "gen0"
            with unittest.mock.patch.object(generation.shutil, "copytree", killed), self.assertRaises(KeyboardInterrupt):
                generation.bootstrap(root, log=lambda *_: None)
            self.assertFalse(dest.exists(), "no champions/gen0 half made")
            self.assertTrue(dest.with_name("gen0.tmp").exists())
            self.assertIsNone(generation.champion(root))
            self.assertEqual(generation.first_champion(root), model, "the preflight judges gen0's model, to be copied")
            self.assertEqual(generation.bootstrap(root, log=lambda *_: None), dest.resolve())
            self.assertTrue(generation.same_tree(model, dest))
            self.assertFalse(dest.with_name("gen0.tmp").exists(), "the leftover is gone")
            self.assertEqual([r["verdict"] for r in json.loads((root / "champions" / "history.json").read_text())], ["bootstrap"])
        with tempfile.TemporaryDirectory() as tmp:
            # Stopped after the rename, before champions/current: the copy is whole, and the next run makes it current
            # as it is.
            root = self.bootstrap_root(Path(tmp))
            model, dest = root / "models" / "gen0", root / "champions" / "gen0"
            with unittest.mock.patch.object(generation, "set_current", side_effect=KeyboardInterrupt), \
                    self.assertRaises(KeyboardInterrupt):
                generation.bootstrap(root, log=lambda *_: None)
            self.assertTrue(generation.same_tree(model, dest))
            self.assertIsNone(generation.champion(root))
            self.assertEqual(generation.first_champion(root), dest)
            with unittest.mock.patch.object(generation, "copy_whole", side_effect=AssertionError("copied again")):
                self.assertEqual(generation.bootstrap(root, log=lambda *_: None), dest.resolve())
        for cut in ({"manifest.json"}, {"manifest.json", "model.onnx", "train"}):
            with tempfile.TemporaryDirectory() as tmp:
                # The code before #3811 copied in place: a copy it left half made, with no champions/current (here
                # with no model, or with the model cut short and no checkpoint), is refused, and kept as it is.
                root = self.bootstrap_root(Path(tmp))
                model, dest = root / "models" / "gen0", root / "champions" / "gen0"
                dest.mkdir(parents=True)
                shutil.copy2(model / "manifest.json", dest / "manifest.json")
                if "model.onnx" in cut:
                    (dest / "model.onnx").write_bytes(b"onnx" * 10)
                    (dest / "train").mkdir()
                before = sorted((str(p.relative_to(dest)), p.is_dir() or p.read_bytes()) for p in dest.rglob("*"))
                for check in (generation.first_champion, generation.bootstrap):
                    with self.assertRaises(SystemExit) as caught:
                        check(root)
                    self.assertIn(f"{dest} is not a whole copy of {model}", str(caught.exception.code))
                self.assertEqual(sorted((str(p.relative_to(dest)), p.is_dir() or p.read_bytes()) for p in dest.rglob("*")), before)
                self.assertIsNone(generation.champion(root))
                self.assertFalse((root / "champions" / "history.json").exists())

    def test_a_root_with_a_champion_is_bootstrapped_as_before(self):
        with tempfile.TemporaryDirectory() as tmp:
            # champions/current names the champion, and the history has the bootstrap's row: kept, whatever models/gen0
            # or champions/gen0 holds, and nothing written.
            root = self.bootstrap_root(Path(tmp))
            (root / "champions" / "gen0").mkdir(parents=True)
            (root / "champions" / "gen0" / "manifest.json").write_text("{}")
            generation.set_current(root, "gen0")
            generation.history(root, generation.bootstrap_entry("then"))
            before = snapshot(root)
            with unittest.mock.patch.object(generation, "copy_whole", side_effect=AssertionError("copied")):
                self.assertEqual(generation.bootstrap(root, log=self.fail), (root / "champions" / "gen0").resolve())
            self.assertEqual(snapshot(root), before)

    def test_current_moves_from_champion_to_champion(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ("gen0", "gen1"):
                (root / "champions" / name).mkdir(parents=True)
                (root / "champions" / name / "manifest.json").write_text(name)
            generation.set_current(root, "gen0")
            generation.set_current(root, "gen1")
            self.assertEqual(generation.champion(root).name, "gen1")
            self.assertEqual((root / "champions" / "current" / "manifest.json").read_text(), "gen1")
            self.assertEqual((root / "champions" / "gen0" / "manifest.json").read_text(), "gen0", "the old champion stays")

    @unittest.skipUnless(sys.platform == "win32", "a junction stands in for a symlink on Windows only")
    def test_current_is_a_junction_where_windows_makes_no_symlink(self):
        def refuse(*_, **__):
            raise OSError("A required privilege is not held by the client")

        with tempfile.TemporaryDirectory() as tmp, unittest.mock.patch.object(Path, "symlink_to", refuse):
            root = Path(tmp)
            for name in ("gen0", "gen1"):
                (root / "champions" / name).mkdir(parents=True)
                (root / "champions" / name / "manifest.json").write_text(name)
            generation.set_current(root, "gen0")
            self.assertEqual(generation.champion(root).name, "gen0")
            generation.set_current(root, "gen1")
            self.assertEqual(generation.champion(root).name, "gen1")
            self.assertEqual((root / "champions" / "gen0" / "manifest.json").read_text(), "gen0", "the old champion stays")

    def test_a_dry_run_plans_every_stage_and_writes_nothing(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            before = sorted(p for p in root.rglob("*"))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", ""])
            text = out.getvalue()
            self.assertEqual(sorted(p for p in root.rglob("*")), before, "a dry run writes nothing")
            self.assertIn("generation 2", text)
            self.assertRegex(text, r"cantrip-selfplay(\.exe)? --model \S+champions[/\\]gen0 --out \S+gen2[/\\]selfplay --games 100 --simulations 32")
            self.assertRegex(text, r"gen2[/\\]selfplay:1 \S+gen1[/\\]selfplay:0.5 \S+matchup:0.2 \S+rw-mirror:0.2")
            self.assertIn("--init " + str(root / "champions" / "gen0" / "train" / "checkpoint.pt"), text)
            self.assertIn("model_parity", text)
            # The gate's default rule is above-half (the project's rule): no SPRT, no early stop unless asked.
            gate = next(line for line in text.splitlines() if " duel --a neural@32 --b neural@32 " in line)
            self.assertRegex(gate, r"--model \S+models[/\\]gen2 --model-b \S+champions[/\\]gen0 .*--mirrors ")
            self.assertNotRegex(gate, r"--sprt|--interval-stop")
            self.assertLess(text.index("duel --a neural@32 --b neural@32"), text.index("[promote]"))

    def test_a_dry_run_resumes_partial_selfplay_and_training(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            (root / "gen2" / "selfplay").mkdir(parents=True)
            (root / "gen2" / "selfplay" / "a.shard.zst").write_bytes(b"x")
            (root / "models" / "gen2" / "train").mkdir(parents=True)
            (root / "models" / "gen2" / "train" / "checkpoint.pt").write_bytes(b"x")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--generation", "2", "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", ""])
            text = out.getvalue()
            self.assertRegex(text, r"cantrip-selfplay(\.exe)? .*--shard-games 100.*--resume")
            self.assertNotRegex(text, r"cantrip-selfplay(\.exe)? .*--traces")
            self.assertRegex(text, r"cantrip_ai.train .*--resume")
            self.assertNotRegex(text, r"cantrip_ai.train .*--init ")

    def test_a_dry_run_with_selfplay_traces_asks_self_play_for_them(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", "",
                                 "--selfplay-traces"])
            self.assertRegex(out.getvalue(), r"cantrip-selfplay(\.exe)? .*--batch \S+ --traces")

    def test_a_dry_run_adds_extra_data_to_the_training_window(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", "",
                                 "--extra-data", "X:/mined/targets:8"])
            self.assertIn("extra: X:/mined/targets:8", out.getvalue())

    def test_a_dry_run_passes_search_settings_to_self_play_and_the_gate(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", "",
                                 "--full-simulations", "256", "--selfplay-search", "Worlds=1", "--selfplay-search",
                                 "Gumbel=true", "--selfplay-full-search", "Worlds=4", "--seat-settings", "+Worlds=1"])
            text = out.getvalue()
            self.assertRegex(text, r"cantrip-selfplay(\.exe)? .*--search Worlds=1 --search Gumbel=true --full-search Worlds=4")
            self.assertRegex(text, r"duel --a neural@32\+Worlds=1 --b neural@32\+Worlds=1 ")

    def test_a_dry_run_passes_the_governor_to_self_play(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", ""])
            text = out.getvalue()
            self.assertRegex(text, rf"cantrip-selfplay(\.exe)? .*--lanes {generation.AUTOSCALE_LANES} ")
            self.assertRegex(text, r"cantrip-selfplay(\.exe)? .*--memory-reserve 6.0 --commit-reserve 6.0 --memory-floor 2.0")
            self.assertNotRegex(text, r"--memory-budget|--no-autoscale|--scale-window")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", "",
                                 "--selfplay-memory-budget", "40", "--selfplay-memory-reserve", "8",
                                 "--selfplay-memory-commit-reserve", "10", "--selfplay-memory-floor", "3",
                                 "--no-selfplay-autoscale", "--lanes", "16", "--selfplay-scale-window", "30",
                                 "--selfplay-scale-min-gain", "0.3", "--selfplay-cpu-ceiling", "0.9"])
            text = out.getvalue()
            self.assertRegex(text, r"cantrip-selfplay(\.exe)? .*--lanes 16 ")
            self.assertRegex(text, r"cantrip-selfplay(\.exe)? .*--memory-budget 40.0 --memory-reserve 8.0 --commit-reserve 10.0 "
                                   r"--memory-floor 3.0 --no-autoscale --scale-window 30.0 --scale-min-gain 0.3 --cpu-ceiling 0.9")

    def test_a_dry_run_with_workers_plans_the_split_and_the_rest_unchanged(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            before = sorted(p for p in root.rglob("*"))
            out = io.StringIO()
            w1 = dict(name="w1", host="192.0.2.2", user="worker", root="D:/compute", os="windows")
            with pool_of(Path(tmp), w1) as home, contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--simulations", "32", "--decks-dir", "",
                                 "--workers", "all"])
                # A dry run leases nothing, and is told no address.
                self.assertFalse((home / "state.json").exists())
            text = out.getvalue()
            self.assertEqual(sorted(p for p in root.rglob("*")), before, "a dry run writes nothing")
            self.assertIn("distributed self-play: 1 worker(s) (w1) and this machine", text)
            self.assertRegex(text, r"to w1:D:/compute/bundle/<hash> and play in D:/compute/gens/\S+/gen2/w1/<attempt>")
            self.assertNotIn("192.0.2.2", text)
            self.assertRegex(text, r"cantrip-selfplay(\.exe)? .*--resume --grant \S+gen2[/\\]dist[/\\]<attempt>.grant --host ")
            self.assertRegex(text, r"cantrip_ai.train ")
            # The workers' server: the native server's settings by default (the python one's are not its own).
            self.assertIn("cantrip-infer --precision fp16 --pipelines 1", text)
            self.assertRegex(text, r"--lease \S+<attempt>.heartbeat --lease-seconds 900")
            shaped = dict(w1, worker=dict(server_args="--precision fp16 --shapes 32,64"))
            with pool_of(Path(tmp), shaped), self.assertRaises(SystemExit) as refused, contextlib.redirect_stdout(io.StringIO()):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--decks-dir", "", "--workers", "all"])
            self.assertIn("--shapes", str(refused.exception))
            # A request the pool cannot serve is the worker manager's refusal, said whole.
            with pool_of(Path(tmp), w1), self.assertRaises(SystemExit) as refused, contextlib.redirect_stdout(io.StringIO()):
                generation.main(["--root", str(root), "--dry-run", "--games", "100", "--decks-dir", "", "--workers", "w9"])
            self.assertIn("no machine is named w9", str(refused.exception))

    def test_a_distributed_generation_is_not_finished_without_its_workers_unless_asked(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            (root / "gen2" / "dist").mkdir(parents=True)
            (root / "gen2" / "dist" / "ledger.json").write_text("{}")
            with self.assertRaises(SystemExit) as refused, contextlib.redirect_stdout(io.StringIO()):
                generation.main(["--root", str(root), "--generation", "2", "--no-build", "--games", "10", "--decks-dir", "",
                                 "--gpu-server", "off", "--stop-after", "selfplay"])
            self.assertIn("--abandon-workers", str(refused.exception))

    def test_stop_writes_the_stop_file_of_the_current_generations_self_play(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,), finished=False)
            with contextlib.redirect_stdout(io.StringIO()):
                path = generation.main(["--root", str(root), "--stop"])
            self.assertEqual(path, root / "gen1" / "selfplay" / "selfplay.stop")
            self.assertEqual(path.read_text(), "")
            with contextlib.redirect_stdout(io.StringIO()):
                generation.main(["--root", str(root), "--stop-now", "--generation", "1"])
            self.assertEqual(path.read_text().strip(), "now")

    def test_run_waits_out_a_graceful_stop_and_raises_stopped(self):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "x.log"
            stop = [sys.executable, "-c", "import sys; print('closing'); sys.exit(3)"]
            for stream in (False, True):
                with self.assertRaises(generation.Stopped) as caught, contextlib.redirect_stderr(io.StringIO()):
                    generation.run(stop, log, False, log=lambda *_: None, stream=stream, stopped_code=3)
                self.assertEqual(caught.exception.code, 3)
                self.assertIn("closing", caught.exception.text)
            with self.assertRaises(SystemExit) as failed:
                generation.run(stop, log, False, log=lambda *_: None)
            self.assertNotIsInstance(failed.exception, generation.Stopped)
            self.assertIn("failed (3)", str(failed.exception))

    def test_a_third_interrupt_kills_a_stopping_process(self):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "x.log"
            slow = [sys.executable, "-c", "import time; time.sleep(60)"]
            said = []
            calls = 0
            real = subprocess.Popen

            class Interrupted(real):
                def wait(self, timeout=None):
                    nonlocal calls
                    calls += 1
                    if calls <= 3:
                        raise KeyboardInterrupt
                    return super().wait(timeout)

            with unittest.mock.patch.object(generation.subprocess, "Popen", Interrupted):
                with self.assertRaises(KeyboardInterrupt):
                    generation.run(slow, log, False, log=said.append, stopped_code=3)
            self.assertEqual(len(said), 4, said)  # the command, then one line an interrupt
            self.assertIn("killing it", said[-1])

    def test_the_inference_server_has_a_process_group_of_its_own(self):
        with tempfile.TemporaryDirectory() as tmp:
            seen = {}

            class Recorded:
                def __init__(self, cmd, **kw):
                    seen.update(kw)
                    raise OSError("not started in a test")

            server = generation.InferenceServer([Path(tmp)], Path(tmp) / "server.log", "cpu", [], False, log=lambda *_: None)
            with unittest.mock.patch.object(generation.subprocess, "Popen", Recorded), self.assertRaises(OSError):
                server.__enter__()
            server.file.close()
            if sys.platform == "win32":
                self.assertEqual(seen.get("creationflags"), subprocess.CREATE_NEW_PROCESS_GROUP)
            else:
                self.assertTrue(seen.get("start_new_session"))

    def test_self_play_stopped_by_its_governor_is_left_to_resume(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            champion = root / "champions" / "gen0"
            (champion / "train").mkdir(parents=True)
            (champion / "manifest.json").write_text("{}")
            (root / "champions" / "current").symlink_to("gen0")

            def stopping(cmd, log_path, dry_run, **kw):
                if "cantrip-selfplay" not in str(cmd[0]):
                    return ""
                self.assertEqual(kw.get("stopped_code"), generation.SELFPLAY_STOPPED)
                out = Path(cmd[cmd.index("--out") + 1])
                out.mkdir(parents=True, exist_ok=True)
                (out / "selfplay-report.json").write_text(json.dumps(dict(
                    Games=12, Stopped=dict(Reason="memory under the floor of 2.0 GB", GamesStopped=3, ExitCode=3))))
                raise generation.Stopped(3, "")

            with unittest.mock.patch.object(generation, "run", stopping), contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(SystemExit) as caught:
                    generation.main(["--root", str(root), "--generation", "2", "--no-build", "--decks-dir", "",
                                     "--gpu-server", "off", "--stop-after", "selfplay"])
            why = str(caught.exception.code)
            self.assertIn("memory under the floor of 2.0 GB", why)
            self.assertIn("12 finished games are in closed shards", why)
            self.assertIn("run the driver again with the same arguments to resume", why)
            record = root / "gen2" / "generation.json"
            stages = json.loads(record.read_text()).get("stages", {}) if record.exists() else {}
            self.assertFalse(stages.get("selfplay", {}).get("done"), "self-play is not marked done")

    def test_a_gate_log_is_reused_only_for_the_same_rule_and_pairing(self):
        log = ("neural@64 against neural@64, 6000 games, 3 decks in the pairings of gate-pairings.txt, each pair one deal, "
               "shuffles from 5.\n" + PAIRED_GATE.replace("neural:decklist@64", "neural@64") + "\nneural@64/gen1: answers\n")
        metagame = "in the pairings of gate-pairings.txt, each pair one deal"
        paired = generation.gate_stop_lines("sprt-paired", False, 2.58, 100, 30)
        self.assertTrue(generation.gate_reusable(log, "gen1", "neural@64", paired, metagame))
        self.assertFalse(generation.gate_reusable(log, "gen2", "neural@64", paired, metagame), "another champion")
        self.assertFalse(generation.gate_reusable(log, "gen1", "neural@32", paired, metagame), "another seat")
        self.assertFalse(generation.gate_reusable(log, "gen1", "neural@64", paired, " decks, each a mirror"), "another pairing")
        for rule in ("sprt", "above-half", "always"):
            lines = generation.gate_stop_lines(rule, False, 2.58, 100, 30)
            self.assertFalse(generation.gate_reusable(log, "gen1", "neural@64", lines, metagame), rule)
        # above-half with its early stop: the interval line, at this run's z and minimums.
        stopped = log.replace("Paired SPRT (pentanomial", "Interval stop (the paired 2.58-sigma interval excludes 50 %, from 100 "
                              "pairs, 30 of them not split): stopped at pair 9.\nIgnored (pentanomial")
        early = generation.gate_stop_lines("above-half", True, 2.58, 100, 30)
        self.assertTrue(generation.gate_reusable(stopped, "gen1", "neural@64", early, metagame))
        self.assertFalse(generation.gate_reusable(stopped, "gen1", "neural@64",
                                                  generation.gate_stop_lines("above-half", True, 1.96, 100, 30), metagame))
        self.assertFalse(generation.gate_reusable(stopped, "gen1", "neural@64",
                                                  generation.gate_stop_lines("above-half", False, 2.58, 100, 30), metagame))

    def test_a_ladder_run_again_replaces_its_generations_rows(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            duel = generation.parse_gate(PAIRED_GATE)
            generation.ladder_record(root, [dict(duel, generation=2, champion="gen2", anchor="gen0", budget="@64")], 2)
            generation.ladder_record(root, [dict(duel, generation=4, champion="gen3", anchor="gen0", budget="@64"),
                                            dict(duel, generation=4, champion="gen3", anchor="tactical", budget="@64")], 4)
            generation.ladder_record(root, [dict(duel, generation=4, champion="gen4", anchor="gen0", budget="@64")], 4)
            rows = generation.ladder_rows(root)
            self.assertEqual([(r["generation"], r["champion"], r["anchor"]) for r in rows], [(2, "gen2", "gen0"), (4, "gen4", "gen0")])
            self.assertEqual((root / "ladder.md").read_text().count("| 4 |"), 1)

    def test_the_deck_pool_leaves_out_what_botlab_leaves_out(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            (d / "aggro.txt").write_text("# Aggro (12 players, 5-0)\n\n20 Mountain\n4 Shock\nLightning Bolt\nDeck\n5 Goblin Guide\n"
                                         "Sideboard\n15 Island\n")
            (d / "short.txt").write_text("# Short (40 players)\n20 Island\n4 Opt\nSideboard\n15 Island\n")
            (d / "run.txt").write_text("seed 3, 12 games\n")
            (d / "commander.txt").write_text("Commander\n1 Atraxa\nCompanion\n1 Lurrus\nDeck\n29 Plains\n")
            self.assertEqual(generation.deck_cards((d / "aggro.txt").read_text()), 30)
            self.assertEqual(generation.deck_cards((d / "commander.txt").read_text()), 29)
            self.assertEqual(generation.deck_pool(d), [("aggro", 12)])
            (d / "landfall.txt").write_text("# Mono-Green Landfall: a Standard meta deck, 11.6% of the metagame (MTGGoldfish).\n"
                                            "60 Forest\nSideboard\n15 Forest\n")
            self.assertEqual(generation.deck_pool(d), [("aggro", 12), ("landfall", 11.6)])

    def test_a_failed_measurement_is_recorded_and_the_generation_goes_on(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            champion = root / "champions" / "gen0"
            (champion / "train").mkdir(parents=True)
            (champion / "manifest.json").write_text("{}")
            (root / "champions" / "current").symlink_to("gen0")
            stages = {n: dict(done=True, seconds=1.0) for n in ("build", "selfplay", "train", "export", "parity")}
            stages["selfplay"].update(games=4, simulations=8, lanes=1, games_per_hour=4.0, samples=40, visit_samples=8,
                                      capped=0, dropped=0, fallbacks=0, first_player=0.5, seeds="1..5")
            stages["train"].update(steps=10, seen=2560, init="gen0", window=[], value_mix=0.0, held_out=dict(value_mse=0.5))
            stages["export"].update(model="models/gen2")
            stages["parity"].update(summary="ok")
            stages["gate"] = dict(done=True, seconds=1.0, wins=6, losses=4, draws=0, games=10, share=0.6, margin=0.3,
                                  champion="gen0", simulations=8, decks="rw-aggro", pentanomial=[0, 0, 3, 0, 2])
            stages["promote"] = dict(done=True, seconds=1.0, accepted=True, champion="gen0", rule="above-half")
            generation.history(root, generation.bootstrap_entry("then"))
            generation.history(root, dict(generation=2, accepted=True))
            rec = generation.Record(root / "gen2", 2, False)
            rec.data.update(stages=stages, champion="gen0")
            rec.save()
            ran = []

            def failing(cmd, *a, **k):
                ran.append(" ".join(map(str, cmd)))
                raise SystemExit("failed (1): botlab duel")

            out = io.StringIO()
            with unittest.mock.patch.object(generation, "run", failing), contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--generation", "2", "--no-build", "--decks-dir", "", "--no-mine",
                                 "--ladder-every", "1", "--ladder-anchors", "tactical",
                                 "--gpu-server", "off", "--device", "cpu"])
            self.assertEqual(len(ran), 1, "the ladder was tried")
            record = json.loads((root / "gen2" / "generation.json").read_text())
            for name in ("ladder",):
                self.assertFalse(record["stages"][name]["done"])
                self.assertIn("botlab duel", record["stages"][name]["failed"])
            self.assertTrue(record["stages"]["retire"]["done"], "the stages after it ran")
            self.assertIn("finished", record)
            self.assertIn("failed, recorded and passed over", out.getvalue())
            self.assertRegex((root / "gen2" / "README.md").read_text(), r"\| ladder \|.*failed, and passed over")

    def measured(self, root: Path, accepted: bool, ladder: dict | None = None) -> tuple[list, dict]:
        """Generation 2 of `root` run from after its promotion (`accepted` or not), with `--ladder-every 1`: the duels
        it tried (each fails), and its record."""
        champion = root / "champions" / "gen0"
        (champion / "train").mkdir(parents=True)
        (champion / "manifest.json").write_text("{}")
        (root / "champions" / "current").symlink_to("gen0")
        stages = {n: dict(done=True, seconds=1.0) for n in ("build", "selfplay", "train", "export", "parity")}
        stages["selfplay"].update(games=4, simulations=8, lanes=1, games_per_hour=4.0, samples=40, visit_samples=8,
                                  capped=0, dropped=0, fallbacks=0, first_player=0.5, seeds="1..5")
        stages["train"].update(steps=10, seen=2560, init="gen0", window=[], value_mix=0.0, held_out=dict(value_mse=0.5))
        stages["export"].update(model="models/gen2")
        stages["parity"].update(summary="ok")
        stages["gate"] = dict(done=True, seconds=1.0, wins=6, losses=4, draws=0, games=10, share=0.6, margin=0.3,
                              champion="gen0", simulations=8, decks="rw-aggro", pentanomial=[0, 0, 3, 0, 2])
        stages["promote"] = dict(done=True, seconds=1.0, accepted=accepted, champion="gen0", rule="above-half")
        if ladder is not None:
            stages["ladder"] = ladder
        generation.history(root, generation.bootstrap_entry("then"))
        generation.history(root, dict(generation=2, accepted=accepted))
        rec = generation.Record(root / "gen2", 2, False)
        rec.data.update(stages=stages, champion="gen0")
        rec.save()
        ran = []

        def failing(cmd, *a, **k):
            ran.append(" ".join(map(str, cmd)))
            raise SystemExit("failed (1): botlab duel")

        with unittest.mock.patch.object(generation, "run", failing), contextlib.redirect_stdout(io.StringIO()):
            generation.main(["--root", str(root), "--generation", "2", "--no-build", "--decks-dir", "", "--no-mine",
                             "--ladder-every", "1", "--ladder-anchors", "tactical", "--gpu-server", "off", "--device", "cpu"])
        return ran, json.loads((root / "gen2" / "generation.json").read_text())

    def retiring_root(self, tmp: Path) -> tuple[Path, list[str]]:
        """Generation 12 of a root of twelve, recorded to its promotion: its retire stage retires gen1..gen4 (gen0 is
        pinned), each its self-play and its model, and the two pinned builds no kept generation names. The root, and
        what the stage deletes by `retention.recorded`'s names."""
        root = root_with(tmp, gens=range(1, 13))
        for n in range(1, 13):
            (root / "models" / f"gen{n}").mkdir(parents=True)
            (root / "models" / f"gen{n}" / "manifest.json").write_text("{}")
        for b in ("b1", "b2"):
            (root / "builds" / b).mkdir(parents=True)
            (root / "builds" / b / "cantrip-selfplay").write_bytes(b"x")
        champion = root / "champions" / "gen0"
        (champion / "train").mkdir(parents=True)
        (champion / "manifest.json").write_text("{}")
        (root / "champions" / "current").symlink_to("gen0")
        stages = {n: dict(done=True, seconds=1.0) for n in ("build", "selfplay", "train", "export", "parity")}
        stages["selfplay"].update(games=4, simulations=8, lanes=1, games_per_hour=4.0, samples=40, visit_samples=8,
                                  capped=0, dropped=0, fallbacks=0, first_player=0.5, seeds="1..5")
        stages["train"].update(steps=10, seen=2560, init="gen0", window=[], value_mix=0.0, held_out=dict(value_mse=0.5))
        stages["export"].update(model="models/gen12")
        stages["parity"].update(summary="ok")
        stages["gate"] = dict(done=True, seconds=1.0, wins=4, losses=6, draws=0, games=10, share=0.4, margin=0.3,
                              champion="gen0", simulations=8, decks="rw-aggro", pentanomial=[0, 2, 3, 0, 0])
        stages["promote"] = dict(done=True, seconds=1.0, accepted=False, champion="gen0", rule="above-half")
        generation.history(root, generation.bootstrap_entry("then"))
        generation.history(root, dict(generation=12, accepted=False))
        rec = generation.Record(root / "gen12", 12, False)
        rec.data.update(stages=stages, champion="gen0")
        rec.save()
        doomed = sorted([*(f"gen{n}/selfplay" for n in range(1, 5)), *(f"models/gen{n}" for n in range(1, 5)),
                         "builds/b1", "builds/b2"])
        return root, doomed

    def run_retire(self, root: Path, *more: str):
        with contextlib.redirect_stdout(io.StringIO()):
            generation.main(["--root", str(root), "--generation", "12", "--no-build", "--decks-dir", "", "--no-mine",
                             "--gpu-server", "off", "--device", "cpu", *more])
        return json.loads((root / "gen12" / "generation.json").read_text())

    def test_a_retire_stage_run_again_to_keep_more_counts_only_what_is_gone(self):
        # Issue #3842, review: the run cut short listed paths it never reached; run again with a plan that keeps some of
        # them (a larger --keep, a generation pinned since, a build a kept generation names since), those stay on disk
        # and are not counted - the record is what is gone, each path once.
        def kept_more(root: Path, how: str) -> list[str]:
            if how == "pin":
                (root / "gen3" / "PINNED").write_text("")
                return []
            if how == "name":
                (root / "gen11" / "generation.json").write_text(json.dumps(dict(generation=11, engine=dict(id="b1"))))
                return []
            return ["--keep", how]

        real_write = Path.write_text
        # Killed at gen1's marker (nothing deleted yet) or at gen2's (gen1's self-play and model gone).
        for kill_at in ("gen1", "gen2"):
            for how in ("10", "11", "pin", "name"):
                with self.subTest(kill_at=kill_at, how=how), tempfile.TemporaryDirectory() as tmp:
                    root, doomed = self.retiring_root(Path(tmp))

                    def write_text(self_, *a, **k):
                        if self_.name == "RETIRED" and self_.parent.name == kill_at:
                            raise KeyboardInterrupt
                        return real_write(self_, *a, **k)

                    with unittest.mock.patch.object(Path, "write_text", write_text), self.assertRaises(KeyboardInterrupt):
                        self.run_retire(root)
                    record = self.run_retire(root, *kept_more(root, how))
                    gone = [p for p in doomed if not (root / p).exists()]
                    self.assertLess(len(gone), len(doomed), "the second plan keeps some of the first's")
                    self.assertEqual(record["stages"]["retire"]["deleted"], len(gone), "what is gone, each path once")
                    if kill_at == "gen2":
                        self.assertIn("gen1/selfplay", gone, "what the first run deleted is counted")

    def test_a_retire_stage_records_what_it_deleted(self):
        with tempfile.TemporaryDirectory() as tmp:
            root, doomed = self.retiring_root(Path(tmp))
            record = self.run_retire(root)
            self.assertEqual([p for p in doomed if (root / p).exists()], [])
            retired = record["stages"]["retire"]
            self.assertEqual(sorted(retired), ["deleted", "done", "finished", "keep", "runs", "seconds"],
                             "the stage's record is as it was: what it deleted, counted, and the generations kept")
            self.assertEqual((retired["deleted"], retired["keep"], retired["runs"]), (len(doomed), 8, 1))
            self.assertNotIn(generation.RETIRING, record, "the list of what it deletes is the unfinished stage's")
            self.assertRegex((root / "gen12" / "README.md").read_text(),
                             rf"\| retire \|.*\| {len(doomed)} path\(s\) deleted, the last 8 generations kept \|")

    def test_a_retire_stage_cut_short_anywhere_and_run_again_records_everything_it_deleted_once(self):
        # Issue #3842. Killed as the list of what it deletes is saved, before each RETIRED marker, before each deletion
        # (and partway into a directory's) and after the last one, before its record: the next run records every path
        # the two runs deleted, each once - what one uninterrupted run records.
        steps = 4 + 10  # gen1..gen4's markers; their self-play and models, and the two builds
        real_rmtree, real_unlink, real_write = shutil.rmtree, Path.unlink, Path.write_text
        real_save, real_put = generation.Record.save, generation.Record.put
        for kill in range(0, steps + 2):
            with self.subTest(kill=kill), tempfile.TemporaryDirectory() as tmp:
                root, doomed = self.retiring_root(Path(tmp))
                planned = {(root / p) for p in doomed}
                count = [0]

                def step():
                    count[0] += 1
                    if count[0] == kill:
                        raise KeyboardInterrupt

                def rmtree(path, *a, **k):
                    if Path(path) in planned:
                        files = sorted(f for f in Path(path).rglob("*") if f.is_file())
                        if files:
                            real_unlink(files[0])  # partway through the directory, then killed
                        step()
                    real_rmtree(path, *a, **k)

                def unlink(self_, *a, **k):
                    if self_ in planned:
                        step()
                    real_unlink(self_, *a, **k)

                def write_text(self_, *a, **k):
                    if self_.name == "RETIRED":
                        step()
                    return real_write(self_, *a, **k)

                def save(self_):
                    if kill == 0 and generation.RETIRING in self_.data:
                        raise KeyboardInterrupt  # as the list is saved: nothing of it, or all of it, is written
                    real_save(self_)

                def put(self_, stage, *a, **k):
                    if kill == steps + 1 and stage == "retire":
                        raise KeyboardInterrupt  # every path deleted, the stage not recorded
                    real_put(self_, stage, *a, **k)

                with unittest.mock.patch.object(shutil, "rmtree", rmtree), \
                        unittest.mock.patch.object(Path, "unlink", unlink), \
                        unittest.mock.patch.object(Path, "write_text", write_text), \
                        unittest.mock.patch.object(generation.Record, "save", save), \
                        unittest.mock.patch.object(generation.Record, "put", put), \
                        self.assertRaises(KeyboardInterrupt):
                    self.run_retire(root)
                left = json.loads((root / "gen12" / "generation.json").read_text())
                self.assertNotIn("retire", left["stages"])
                if kill > 0:
                    self.assertEqual(left[generation.RETIRING], doomed, "the whole plan, recorded before any deletion")
                record = self.run_retire(root)
                self.assertEqual([p for p in doomed if (root / p).exists()], [], "the next run finishes the deletions")
                retired = record["stages"]["retire"]
                self.assertEqual(sorted(retired), ["deleted", "done", "finished", "keep", "runs", "seconds"])
                self.assertEqual((retired["deleted"], retired["keep"], retired["runs"]), (len(doomed), 8, 2),
                                 "every path either run deleted, once")
                self.assertNotIn(generation.RETIRING, record)

    def test_a_build_it_cannot_delete_fails_the_retire_stage_and_is_counted_only_once_gone(self):
        # Issue #3854: a pinned build held open (on Windows, a binary a leftover process runs) is not deleted, and was
        # logged and counted as if it were. It fails the stage as a generation it cannot delete does: the error names
        # it, the saved list stays, nothing is counted; run again once it is let go, the stage deletes it and counts
        # every path once - or, named by a kept generation since, keeps it and does not count it.
        real_rmtree = shutil.rmtree
        for then in ("released", "named"):
            with self.subTest(then=then), tempfile.TemporaryDirectory() as tmp:
                root, doomed = self.retiring_root(Path(tmp))
                held = root / "builds" / "b1"

                def rmtree(path, *a, **k):
                    if Path(path) == held:
                        if k.get("ignore_errors"):
                            return  # what the error, ignored, leaves: the build as it was
                        raise PermissionError(13, "The process cannot access the file because it is being used by "
                                                  "another process", str(held / "cantrip-selfplay"))
                    real_rmtree(path, *a, **k)

                out = io.StringIO()
                with unittest.mock.patch.object(shutil, "rmtree", rmtree), contextlib.redirect_stdout(out), \
                        self.assertRaises(OSError) as caught:
                    generation.main(["--root", str(root), "--generation", "12", "--no-build", "--decks-dir", "",
                                     "--no-mine", "--gpu-server", "off", "--device", "cpu"])
                self.assertIn(f"the pinned build {held} could not be deleted", str(caught.exception))
                self.assertIn("being used by another process", str(caught.exception))
                self.assertTrue((held / "cantrip-selfplay").exists())
                said = status.read(root, 12)
                self.assertEqual((said["state"], said["stage"], said["transient"]), ("failed", "retire", None),
                                 "a failure, said: not a transient one the loop runs past")
                self.assertIn(str(held), said["error"])
                left = json.loads((root / "gen12" / "generation.json").read_text())
                self.assertNotIn("retire", left["stages"], "nothing counted")
                self.assertEqual(left[generation.RETIRING], doomed, "the list stays saved for the next run")

                if then == "named":
                    (root / "gen11" / "generation.json").write_text(json.dumps(dict(generation=11, engine=dict(id="b1"))))
                record = self.run_retire(root)
                self.assertNotIn(generation.RETIRING, record)
                retired = record["stages"]["retire"]
                if then == "released":
                    self.assertEqual([p for p in doomed if (root / p).exists()], [])
                    self.assertEqual((retired["deleted"], retired["runs"]), (len(doomed), 2), "every path, once")
                else:
                    self.assertEqual([p for p in doomed if (root / p).exists()], ["builds/b1"])
                    self.assertEqual(retired["deleted"], len(doomed) - 1, "the build kept is not counted")

    def test_only_a_generation_that_promoted_plays_the_ladder(self):
        with tempfile.TemporaryDirectory() as tmp:
            # Rejected: the champion is the one an earlier ladder measured, and no duel is played.
            ran, record = self.measured(root_with(Path(tmp), gens=(1,)), accepted=False)
            self.assertEqual(ran, [])
            self.assertNotIn("ladder", record["stages"])
            self.assertIn("finished", record)
        with tempfile.TemporaryDirectory() as tmp:
            ran, record = self.measured(root_with(Path(tmp), gens=(1,)), accepted=True)
            self.assertEqual(len(ran), 1)
            self.assertRegex(ran[0], r"duel --a neural@64 --b tactical ")
            self.assertIn("ladder", record["stages"])
        with tempfile.TemporaryDirectory() as tmp:
            # A resumed generation whose ladder is recorded keeps it, promoted or not, and plays nothing.
            duel = generation.parse_gate(PAIRED_GATE)
            kept = dict(done=True, seconds=5.0, rows=[dict(duel, champion="gen0", anchor="tactical", budget="@64")])
            ran, record = self.measured(root_with(Path(tmp), gens=(1,)), accepted=False, ladder=kept)
            self.assertEqual(ran, [])
            self.assertEqual(record["stages"]["ladder"]["rows"][0]["anchor"], "tactical")
            self.assertRegex((Path(tmp) / "gen2" / "README.md").read_text(), r"\| ladder \|.*gen0 against tactical at @64")

    def test_the_network_only_duel_is_no_stage(self):
        self.assertNotIn("netduel", generation.STAGES)
        self.assertNotIn("netduel", generation.MEASUREMENTS)
        with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            generation.main(["--root", tmp, "--dry-run", "--net-duel-games", "10"])
        # An older generation's record that holds one still loads and prints (and a retrain sets it aside: below).
        duel = generation.parse_gate(PAIRED_GATE)
        readme = generation.readme(dict(generation=3, started="then", stages=dict(
            netduel=dict(done=True, seconds=60.0, champion="gen2", decks="3 decks", **duel))))
        self.assertRegex(readme, r"\| netduel \|.*candidate gen3 against gen2.*by pair 50\.6%")

    def test_the_gate_is_recorded_by_matchup_and_a_low_matchup_is_flagged(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            champion = root / "champions" / "gen0"
            (champion / "train").mkdir(parents=True)
            (champion / "manifest.json").write_text("{}")
            (root / "champions" / "current").symlink_to("gen0")
            model = root / "models" / "gen2"
            model.mkdir(parents=True)
            (model / "manifest.json").write_text("{}")
            stages = {n: dict(done=True, seconds=1.0) for n in ("build", "selfplay", "train", "export", "parity")}
            stages["selfplay"].update(games=4, simulations=8, lanes=1, games_per_hour=4.0, samples=40, visit_samples=8,
                                      capped=0, dropped=0, fallbacks=0, first_player=0.5, seeds="1..5")
            stages["train"].update(steps=10, seen=2560, init="gen0", window=[], value_mix=0.0, held_out=dict(value_mse=0.5))
            stages["export"].update(model="models/gen2")
            stages["parity"].update(summary="ok")
            rec = generation.Record(root / "gen2", 2, False)
            rec.data.update(stages=stages, champion="gen0")
            rec.save()
            logs = root / "gen2" / "logs"
            logs.mkdir()
            (logs / "gate.log").write_text(
                "neural@64 against neural@64, 1200 games, rw-aggro vs ub-reanimator, shuffles from 20000001.\n" + GATE +
                "\nneural@64/gen0: the network's 1 answers\nneural@64/gen2: the network's 1 answers\n")
            # The gate's games, as BotLab's --results keeps them: the mirror of `red` lost (30 of 40 pairs lost both
            # games, 10 split), every other pair split.
            rows, game = [], 0
            for decks, pairs, lost in ((("red", "red"), 40, 30), (("red", "blue"), 40, 0), (("blue", "blue"), 40, 0)):
                for k in range(pairs):
                    for seat, points in ((1, 0 if k < lost else 1), (2, 0)):
                        rows.append("\t".join(map(str, (game, game // 2, 7, seat, *decks, 2, points, 1, 9))))
                        game += 1
            (logs / "gate-results.tsv").write_text(generation.duels.COLUMNS + "\n" + "\n".join(rows) + "\n")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                generation.main(["--root", str(root), "--generation", "2", "--no-build", "--decks-dir", "", "--accept", "sprt",
                                 "--no-mine"])
            table = json.loads((root / "gen2" / "generation.json").read_text())["stages"]["gate"]["matchups"]
            by = {r["matchup"]: r for r in table["rows"]}
            self.assertEqual([r["matchup"] for r in table["rows"]],
                             ["all", "mirrors", "non-mirrors", "blue vs blue", "blue vs red", "red vs red"])
            self.assertEqual((by["red vs red"]["pairs"], by["red vs red"]["share"], by["red vs red"]["flagged"]), (40, 0.125, True))
            self.assertEqual((by["blue vs red"]["share"], by["blue vs red"]["flagged"]), (0.5, False))
            self.assertIn("WARNING: gate, red vs red: 12.5% +/- 6.8% by pair over 40 pairs (z -10.8)", out.getvalue())
            readme = (root / "gen2" / "README.md").read_text()
            self.assertLess(readme.index("WARNING"), readme.index("| stage |"), "what is flagged comes first")
            self.assertIn("> - **gate, red vs red: 12.5% +/- 6.8% by pair over 40 pairs (z -10.8)**", readme)
            self.assertIn("## gate by matchup", readme)
            self.assertIn("| red vs red | 40 | 12.5% +/- 6.8% | -10.8 | 30 / 10 / 0 | **LOW** |", readme)
            self.assertIn("| blue vs red | 40 | 50.0% +/- 0.0% | - | 0 / 40 / 0 |  |", readme)

    def test_retrain_sets_a_rejected_attempt_aside(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=(1,))
            gen1 = root / "gen1"
            (gen1 / "logs").mkdir()
            for stage in ("selfplay", "train", "gate"):
                (gen1 / "logs" / f"{stage}.log").write_text(stage)
            (root / "models" / "gen1" / "train").mkdir(parents=True)
            (root / "models" / "gen1" / "train" / "metrics.json").write_text("{}")
            stages = {n: dict(done=True, seconds=60.0) for n in generation.STAGES + generation.RETIRED}
            stages["selfplay"].update(games=4, simulations=8, lanes=1, games_per_hour=4.0, samples=40, visit_samples=8, capped=0,
                                      dropped=0, fallbacks=0, first_player=0.5, seeds="1..5")
            stages["heldout"].update(directory="heldout", games=1000, shards=10, source="gen1")
            stages["train"].update(steps=10, seen=2560, init="gen0", window=[], value_mix=0.0, held_out=dict(value_mse=0.5),
                                   fixed_eval=dict(policy_ce=0.084, top1=0.97, value_mse=0.6))
            stages["export"].update(model="models/gen1")
            stages["parity"].update(summary="ok")
            duel = generation.parse_gate(PAIRED_GATE)
            stages["netduel"].update(duel, champion="gen0", decks="3 decks")
            stages["evaluate"].update(directory="heldout", games=1000, positions=470000,
                                      networks=dict(gen1=dict(value_mse=0.6, ece=0.02, policy_ce=0.5, top1=0.89, choices=18000)),
                                      seats=[dict(deck="red", positions=900, games=40, outcome=0.3, flagged=["gen1"],
                                                  networks=dict(gen1=dict(value=-0.9, heuristic=-5.1, residual=0.4),
                                                                gen0=dict(value=0.25, heuristic=0.4, residual=0.1)))],
                                      paired=dict(of="gen1", against="gen0",
                                                  value_mse=dict(diff=0.021, half=0.004, games=40, n=900),
                                                  policy_ce=dict(diff=-0.003, half=0.002, games=40, n=300)))
            stages["gate"].update(wins=6, losses=4, draws=0, games=10, share=0.6, margin=0.3, llr=0.1, sprt="no verdict",
                                  champion="gen0", simulations=8, decks="rw-aggro")
            stages["promote"].update(accepted=False, champion="gen0", rule="sprt")
            stages["ladder"].update(rows=[dict(duel, champion="gen0", anchor="tactical", budget="@64")])
            stages["retire"].update(deleted=0, keep=8)
            rec = generation.Record(gen1, 1, False)
            rec.data.update(stages=stages, champion="gen0", finished="then")
            rec.save()
            readme = (gen1 / "README.md").read_text()
            self.assertIn("expected to rise as the policy improves", readme, "the fixed eval says what it measures")
            self.assertRegex(readme, r"\| netduel \|.*by pair 50\.6% \+/- 0\.3% over 3000 pairs \(0 / 0\.5 / 1 / 1\.5 / 2: 12 / 30 / 2900 / 40 / 18")
            self.assertRegex(readme, r"\| evaluate \|.*gen1: value MSE 0\.6000, ECE 0\.0200, policy CE 0\.5000, top-1 0\.890 on 18000 targets")
            self.assertRegex(readme, r"\| ladder \|.*gen0 against tactical at @64")
            self.assertRegex(readme, r"\| evaluate \|.*gen1 less gen0, paired by game \(40 games; below zero is better\): "
                                     r"value MSE \+0\.0210 \+/- 0\.0040, policy CE -0\.0030 \+/- 0\.0020; by seat below")
            self.assertIn("> - **red's seat: gen1 values it -0.90 on average where its outcomes average +0.30 (900 positions)**", readme)
            self.assertIn("| red | 900 | +0.30 | -0.90 (-5.10 / +0.40) | +0.25 (+0.40 / +0.10) | **OFF: gen1** |", readme)

            # The distributed stages' ledgers beside self-play's: the gate's and the miner's go with the attempt.
            for d in ("gate", "replay-first", "judge-forks-a", "incoming", "logs"):
                (gen1 / "dist" / d).mkdir(parents=True)
            (gen1 / "dist" / "ledger.json").write_text("{}")
            (gen1 / "dist" / "gate" / "ledger.json").write_text("{}")

            class Args:
                retrain, dry_run = "value overfit", False

            with contextlib.redirect_stdout(io.StringIO()):
                generation.retrain(rec, gen1, root / "models" / "gen1", Args)
            self.assertEqual(sorted(x.name for x in (gen1 / "dist" / "attempt1").iterdir()),
                             ["gate", "judge-forks-a", "replay-first"])
            self.assertTrue((gen1 / "dist" / "attempt1" / "gate" / "ledger.json").exists())
            self.assertTrue((gen1 / "dist" / "ledger.json").exists(), "self-play's ledger stays")
            self.assertTrue((gen1 / "dist" / "incoming").is_dir() and (gen1 / "dist" / "logs").is_dir())
            self.assertEqual(sorted(rec.data["stages"]), ["build", "heldout", "reanalyse", "selfplay"],
                             "self-play and the held-out set are kept, and the deep targets made of its games")
            self.assertEqual(rec.data["attempts"][0]["reason"], "value overfit")
            self.assertTrue((gen1 / "logs" / "attempt1" / "gate.log").exists())
            self.assertTrue((gen1 / "logs" / "attempt1" / "metrics.json").exists())
            self.assertTrue((gen1 / "logs" / "selfplay.log").exists())
            self.assertFalse((root / "models" / "gen1").exists())
            self.assertIn("| attempt 1 |", (gen1 / "README.md").read_text())
            with self.assertRaises(SystemExit):  # the attempt in progress is not rejected yet
                generation.retrain(rec, gen1, root / "models" / "gen1", Args)


def line_root(tmp: Path) -> Path:
    """A root as a line leaves it, made by the driver's own functions: gen0 bootstrapped, gen1 promoted (its copy and
    CHAMPION.json, `current` moved, its history row and its record's promote stage), gen2 rejected against gen1;
    champions/current names gen1, and gen3 is next."""
    root = root_with(tmp, gens=(1, 2))
    for n in (0, 1, 2):
        model = root / "models" / f"gen{n}"
        (model / "train").mkdir(parents=True, exist_ok=True)
        (model / "manifest.json").write_text(f"gen{n}")
        (model / "train" / "checkpoint.pt").write_bytes(b"pt" * 100)
    generation.bootstrap(root, log=lambda *_: None)
    entry = dict(generation=1, accepted=True, against="gen0")
    generation.copy_whole(root / "models" / "gen1", root / "champions" / "gen1", {"CHAMPION.json": json.dumps(entry)})
    generation.set_current(root, "gen1")
    generation.history(root, entry)
    generation.history(root, dict(generation=2, accepted=False, against="gen1"))
    for n, ok in ((1, True), (2, False)):
        path = root / f"gen{n}" / "generation.json"
        record = json.loads(path.read_text())
        record["stages"]["promote"] = dict(done=True, accepted=ok, champion="gen1")
        path.write_text(json.dumps(record))
    return root


def snapshot(root: Path) -> list:
    """Every entry under `root` as it is: a link by what it names, a file by its bytes (no link followed)."""
    out = []
    for dirpath, dirnames, filenames in os.walk(root):
        for name in dirnames + filenames:
            p = Path(dirpath) / name
            target = generation._link_target(p)
            out.append((str(p.relative_to(root)), target if target is not None else None if p.is_dir() else p.read_bytes()))
    return sorted(out, key=lambda e: e[0])


@contextlib.contextmanager
def windows_swap(kill: bool = False):
    """`set_current` as Windows runs it - `os.replace` refusing to put a directory link over another - on any machine,
    and with `kill`, the driver killed as it renames current.tmp into place (after the old link was removed)."""
    real_rename, real_replace = os.rename, os.replace

    def replace(src, dst):
        if Path(dst).name == "current" and os.path.lexists(dst):
            raise PermissionError(5, "Access is denied")
        return real_replace(src, dst)

    def rename(src, dst):
        if kill and Path(src).name == "current.tmp" and Path(dst).name == "current":
            raise KeyboardInterrupt
        return real_rename(src, dst)

    with unittest.mock.patch.object(generation, "WINDOWS", True), \
            unittest.mock.patch.object(generation.os, "replace", replace), \
            unittest.mock.patch.object(generation.os, "rename", rename):
        yield


def refuse_symlinks(*_, **__):
    raise OSError("A required privilege is not held by the client")


class LostChampionTest(unittest.TestCase):
    """Issue #3819: a `champions/current` lost on a root that has had a champion is never answered by making gen0 the
    champion again."""

    def quiet(self):
        logs = []
        return logs, logs.append

    def history(self, root: Path) -> list:
        return json.loads((root / "champions" / "history.json").read_text())

    def test_a_lost_current_is_repaired_to_the_champion_the_root_had_never_gen0(self):
        def removed(tmp: Path) -> Path:
            root = line_root(tmp / "line")
            generation._unlink(root / "champions" / "current")
            return root

        def moved(tmp: Path) -> Path:
            # A junction is absolute: as one is, `current` names the champion by its full path, and the root is moved.
            root = line_root(tmp / "old")
            generation._unlink(root / "champions" / "current")
            (root / "champions" / "current").symlink_to(root / "champions" / "gen1", target_is_directory=True)
            os.rename(root, tmp / "new")
            return tmp / "new"

        def copied(tmp: Path) -> Path:
            # The same, the root copied: the old one is still there, and `current` would serve its champion.
            root = line_root(tmp / "old")
            shutil.copytree(root, tmp / "new", ignore=lambda d, names: ["current"] if Path(d).name == "champions" else [])
            (tmp / "new" / "champions" / "current").symlink_to(root / "champions" / "gen1", target_is_directory=True)
            return tmp / "new"

        def promoted_twice(tmp: Path) -> Path:
            # A promote stage run again after its history row, before its record: gen1's row twice, against gen0.
            root = removed(tmp)
            rows = self.history(root)
            rows.insert(2, rows[1])
            (root / "champions" / "history.json").write_text(json.dumps(rows))
            return root

        for make, state in ((removed, "is missing"), (moved, "which is not there"), (copied, "outside"),
                            (promoted_twice, "is missing")):
            with self.subTest(make.__name__), tempfile.TemporaryDirectory() as tmp:
                root = make(Path(tmp))
                champions = root / "champions"
                self.assertIsNone(generation.champion(root))
                before = self.history(root)
                kind, found, why = generation.plan_champion(root)
                self.assertEqual((kind, found), ("repair", champions / "gen1"))
                self.assertIn(state, why)
                self.assertIn(f"agree that gen1 is the champion, a whole copy in {champions / 'gen1'}", why)
                logs, log = self.quiet()
                warned = []
                with unittest.mock.patch.object(generation, "copy_whole", side_effect=AssertionError("copied")):
                    self.assertEqual(generation.bootstrap(root, log=log, warn=warned.append), (champions / "gen1").resolve())
                self.assertEqual(logs, [f"WARNING: {why}"])
                self.assertEqual(warned, [why])
                self.assertEqual(generation.champion(root), (champions / "gen1").resolve())
                self.assertEqual(self.history(root), before, "no row: nothing was bootstrapped or promoted")
                self.assertEqual(generation.plan_champion(root)[0], "current")
                self.assertEqual(generation.bootstrap(root, log=log), (champions / "gen1").resolve())
                self.assertEqual(len(logs), 1, "repaired once, then healthy")

    def test_a_healthy_root_reached_by_another_path_is_left_as_it_is(self):
        # A junction holds a path of the machine that made it; the same root reached by another path (a share, an
        # alias) follows it to its own champion. Here the root is reached through a second link to it, its `current`
        # an absolute link, and the text stored in that link names a path this machine has not got.
        with tempfile.TemporaryDirectory() as tmp:
            real = line_root(Path(tmp) / "real")
            generation._unlink(real / "champions" / "current")
            (real / "champions" / "current").symlink_to(real / "champions" / "gen1", target_is_directory=True)
            root = Path(tmp) / "alias"
            root.symlink_to(real, target_is_directory=True)
            before = snapshot(real)
            stored = "C:\\Users\\someone-else\\ai-data\\champions\\gen1"
            readlink = os.readlink

            def elsewhere(path, *a, **k):
                return stored if Path(path).name == "current" else readlink(path, *a, **k)

            with unittest.mock.patch.object(generation.os, "readlink", elsewhere):
                self.assertEqual(generation.champion(root), (real / "champions" / "gen1").resolve())
                self.assertEqual(generation.plan_champion(root)[0], "current")
                with unittest.mock.patch.object(generation, "set_current", side_effect=AssertionError("re-pointed")):
                    self.assertEqual(generation.bootstrap(root, log=self.fail), (real / "champions" / "gen1").resolve())
            self.assertEqual(snapshot(real), before)

    def test_a_current_that_leads_to_a_champion_is_never_removed_to_be_repaired(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = line_root(Path(tmp))
            before = snapshot(root)
            # Were `champion` ever to misjudge it, the repair refuses to touch a `current` that leads to a champion.
            with unittest.mock.patch.object(generation, "champion", return_value=None), \
                    self.assertRaises(SystemExit) as caught:
                generation.bootstrap(root, log=self.fail)
            self.assertIn("one of this root's champions, and yet was judged lost: nothing was changed",
                          str(caught.exception.code))
            self.assertEqual(snapshot(root), before)

    def test_a_current_that_is_no_link_stops_the_run(self):
        def directory(current: Path):
            shutil.copytree(current.parent / "gen1", current)
            return "is a directory, not a link to a champion"

        def text(current: Path):
            current.write_text("gen1")  # a checkout without symlinks writes the link's target as a file
            return "is a file holding 'gen1', not a link to a champion"

        for make in (directory, text):
            with self.subTest(make.__name__), tempfile.TemporaryDirectory() as tmp:
                root = line_root(Path(tmp))
                current = root / "champions" / "current"
                generation._unlink(current)
                said = make(current)
                self.assertIsNone(generation.champion(root))
                before = snapshot(root)
                for check in (generation.plan_champion, generation.bootstrap):
                    with self.assertRaises(SystemExit) as caught:
                        check(root)
                    self.assertIn(f"{current} {said}", str(caught.exception.code))
                    self.assertIn("Nothing was changed", str(caught.exception.code))
                self.assertEqual(snapshot(root), before)

    def test_a_bootstrapped_root_that_lost_current_gets_gen0_back_and_no_second_bootstrap(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = root_with(Path(tmp), gens=())
            (root / "models" / "gen0" / "model.onnx").write_bytes(b"onnx")
            generation.bootstrap(root, log=lambda *_: None)
            generation._unlink(root / "champions" / "current")
            logs, log = self.quiet()
            with unittest.mock.patch.object(generation, "copy_whole", side_effect=AssertionError("copied")):
                self.assertEqual(generation.bootstrap(root, log=log), (root / "champions" / "gen0").resolve())
            self.assertTrue(logs[0].startswith(f"WARNING: {root / 'champions' / 'current'} is missing"))
            self.assertEqual([r["verdict"] for r in self.history(root)], ["bootstrap"])

    def test_a_lost_current_whose_evidence_disagrees_stops_and_changes_nothing(self):
        def stray_directory(root):
            (root / "champions" / "gen5").mkdir()
            (root / "champions" / "gen5" / "manifest.json").write_text("{}")
            return f"{root / 'champions' / 'gen5'} is a champion's directory that"

        def against(root):
            rows = json.loads((root / "champions" / "history.json").read_text())
            rows[-1]["against"] = "gen0"
            (root / "champions" / "history.json").write_text(json.dumps(rows))
            return "row 3 (generation 2) was played against gen0, but the rows before it leave gen1 the champion"

        def record(root):
            path = root / "gen2" / "generation.json"
            data = json.loads(path.read_text())
            data["stages"]["promote"] = dict(done=True, accepted=True, champion="gen2")
            path.write_text(json.dumps(data))
            return "records that gen2 was promoted"

        def last_record(root):
            path = root / "gen2" / "generation.json"
            data = json.loads(path.read_text())
            data["stages"]["promote"]["champion"] = "gen0"
            path.write_text(json.dumps(data))
            return "records gen0 as the champion after it"

        def not_whole(root):
            (root / "models" / "gen1" / "extra.onnx").write_bytes(b"x")
            return f"is not a whole copy of {root / 'models' / 'gen1'}"

        def no_champion_json(root):
            (root / "champions" / "gen1" / "CHAMPION.json").unlink()
            return "has no CHAMPION.json"

        def no_copy(root):
            shutil.rmtree(root / "champions" / "gen1")
            return "is not there or has no manifest.json"

        def stray_tmp(root):
            (root / "champions" / "current.tmp").symlink_to("gen0", target_is_directory=True)
            return "champions/current.tmp names gen0, which is neither"

        def dangling_elsewhere(root):
            (root / "champions" / "current").symlink_to("gen7", target_is_directory=True)
            return "champions/current names gen7, which is neither"

        def no_history(root):
            (root / "champions" / "history.json").unlink()
            return "has no rows"

        def unreadable(root):
            (root / "champions" / "history.json").write_text("[{")
            return "cannot be read"

        for spoil in (stray_directory, against, record, last_record, not_whole, no_champion_json, no_copy, stray_tmp,
                      dangling_elsewhere, no_history, unreadable):
            with self.subTest(spoil.__name__), tempfile.TemporaryDirectory() as tmp:
                root = line_root(Path(tmp))
                generation._unlink(root / "champions" / "current")
                said = spoil(root)
                before = snapshot(root)
                for check in (generation.plan_champion, generation.bootstrap):
                    with self.assertRaises(SystemExit) as caught:
                        check(root)
                    why = str(caught.exception.code)
                    self.assertIn("so gen0 is not made the champion again; but its records do not agree", why)
                    self.assertIn(said, why)
                    self.assertIn("Nothing was changed", why)
                self.assertEqual(snapshot(root), before)
                self.assertIsNone(generation.champion(root))

    def test_a_fresh_root_is_bootstrapped_as_before_even_with_a_swap_cut_short(self):
        with tempfile.TemporaryDirectory() as tmp:
            # The bootstrap killed as it renamed current.tmp into place: only current.tmp, naming gen0, and no history.
            root = root_with(Path(tmp), gens=())
            (root / "models" / "gen0" / "model.onnx").write_bytes(b"onnx")
            with unittest.mock.patch.object(generation.os, "replace", side_effect=KeyboardInterrupt), \
                    self.assertRaises(KeyboardInterrupt):
                generation.bootstrap(root, log=lambda *_: None)
            self.assertTrue(os.path.lexists(root / "champions" / "current.tmp"))
            self.assertIsNone(generation.lost_champion(root), "a root that never had a champion")
            self.assertEqual(generation.plan_champion(root), ("bootstrap", root / "champions" / "gen0", None))
            self.assertEqual(generation.bootstrap(root, log=lambda *_: None), (root / "champions" / "gen0").resolve())
            self.assertFalse(os.path.lexists(root / "champions" / "current.tmp"))
            self.assertEqual([r["verdict"] for r in self.history(root)], ["bootstrap"])

    def test_a_swap_never_leaves_neither_name(self):
        unlink = generation._unlink

        def watched(path: Path):
            other = path.with_name("current.tmp" if path.name == "current" else "current")
            if path.name in ("current", "current.tmp") and os.path.lexists(path):
                self.assertTrue(os.path.lexists(other), f"{path.name} removed with no {other.name} there")
            unlink(path)

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ("gen0", "gen1", "gen2"):
                (root / "champions" / name).mkdir(parents=True)
                (root / "champions" / name / "manifest.json").write_text(name)
            generation.set_current(root, "gen0")
            with unittest.mock.patch.object(generation, "_unlink", watched):
                with windows_swap(kill=True), self.assertRaises(KeyboardInterrupt):
                    generation.set_current(root, "gen1")
                self.assertFalse(os.path.lexists(root / "champions" / "current"))
                self.assertEqual(os.readlink(root / "champions" / "current.tmp"), "gen1")
                # The next swap renames the one left into place before anything else, then swaps as ever.
                with windows_swap():
                    generation.set_current(root, "gen2")
            self.assertEqual(generation.champion(root).name, "gen2")
            self.assertFalse(os.path.lexists(root / "champions" / "current.tmp"))

    def test_a_swap_cut_short_on_windows_is_finished_when_it_named_the_champion(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = line_root(Path(tmp))
            with windows_swap(kill=True), self.assertRaises(KeyboardInterrupt):
                generation.set_current(root, "gen1")
            self.assertIsNone(generation.champion(root))
            kind, found, why = generation.plan_champion(root)
            self.assertEqual((kind, found.name), ("repair", "gen1"))
            self.assertIn(f"the {root / 'champions' / 'current.tmp'} a swap cut short left is replaced", why)
            with windows_swap():
                generation.bootstrap(root, log=lambda *_: None)
            self.assertEqual(generation.champion(root), (root / "champions" / "gen1").resolve())
            self.assertFalse(os.path.lexists(root / "champions" / "current.tmp"))
            self.assertEqual(len(self.history(root)), 3)

    @unittest.skipUnless(sys.platform == "win32", "a junction stands in for a symlink on Windows only")
    def test_a_junction_cut_short_or_left_by_a_moved_root_is_repaired(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = line_root(Path(tmp) / "old")
            with unittest.mock.patch.object(Path, "symlink_to", refuse_symlinks):
                generation.set_current(root, "gen1")  # a junction now
                self.assertTrue(Path(generation._link_target(root / "champions" / "current")).is_absolute())
                with windows_swap(kill=True), self.assertRaises(KeyboardInterrupt):
                    generation.set_current(root, "gen1")
                self.assertFalse(os.path.lexists(root / "champions" / "current"))
                self.assertEqual(generation.plan_champion(root)[:2], ("repair", root / "champions" / "gen1"))
                generation.bootstrap(root, log=lambda *_: None)
                self.assertEqual(generation.champion(root), (root / "champions" / "gen1").resolve())
                # The root moved: the junction names the old path.
                os.rename(root, Path(tmp) / "new")
                root = Path(tmp) / "new"
                self.assertIsNone(generation.champion(root))
                logs, log = self.quiet()
                generation.bootstrap(root, log=log)
                self.assertIn("which is not there", logs[0])
            self.assertEqual(generation.champion(root), (root / "champions" / "gen1").resolve())
            self.assertEqual(len(self.history(root)), 3)

    def test_a_promotion_cut_short_in_its_swap_is_finished_by_the_next_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            case = GenerationTest("test_a_finished_gate_in_the_log_is_recorded_and_promoted")
            root = case.gated_root(Path(tmp))
            shutil.copytree(root / "champions" / "gen0", root / "models" / "gen0", dirs_exist_ok=True)
            with windows_swap(kill=True), self.assertRaises(KeyboardInterrupt):
                case.promote_gen2(root)
            champions = root / "champions"
            self.assertFalse(os.path.lexists(champions / "current"))
            self.assertEqual(os.readlink(champions / "current.tmp"), "gen2")
            self.assertTrue((champions / "gen2" / "CHAMPION.json").exists())
            kind, found, why = generation.plan_champion(root)
            self.assertEqual((kind, found.name), ("repair", "gen0"))
            self.assertIn(f"{champions / 'gen2'} is gen2's promotion under way, which its promote stage finishes", why)
            # Run again: `current` names gen0 again (the history's champion), and the promote stage, not recorded,
            # promotes gen2 as it would have.
            with windows_swap():
                out = case.promote_gen2(root)
            self.assertIn(f"WARNING: {why}", out)
            self.assertEqual(generation.champion(root), (champions / "gen2").resolve())
            self.assertFalse(os.path.lexists(champions / "current.tmp"))
            self.assertEqual([(r["generation"], r["accepted"]) for r in self.history(root)], [(0, True), (2, True)])
            record = json.loads((root / "gen2" / "generation.json").read_text())
            self.assertTrue(record["stages"]["promote"]["accepted"])
            self.assertIn(why, record["flagged"])


class BootstrapRowTest(unittest.TestCase):
    """Issue #3834: the bootstrap's history row - which `promotions` counts as the first promotion - is written once
    however the bootstrap is interrupted, and a history without it is given it back where the root's records agree,
    or the run stops changing nothing."""

    case = GenerationTest("test_a_finished_gate_in_the_log_is_recorded_and_promoted")

    def history(self, root: Path) -> list:
        return json.loads((root / "champions" / "history.json").read_text())

    def bootstrap(self, root: Path, at: str = "T1") -> tuple[list, list]:
        logs, warned = [], []
        with unittest.mock.patch.object(generation, "now", return_value=at):
            generation.bootstrap(root, log=logs.append, warn=warned.append)
        return logs, warned

    def test_a_bootstrap_killed_at_any_point_ends_as_one_run_would(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = self.case.bootstrap_root(Path(tmp))
            self.bootstrap(root)
            once = snapshot(root)
            self.assertEqual(self.history(root), [generation.bootstrap_entry("T1")])
        copytree, replace = shutil.copytree, generation.distributed.replace

        def killed_copy(src, dst, **kw):
            def copy(s, d, **k):
                if Path(s).name == "model.onnx":
                    raise KeyboardInterrupt
                return shutil.copy2(s, d, **k)

            return copytree(src, dst, copy_function=copy, **kw)

        def history_replaced(tmp, path):
            if Path(path).name == "history.json":
                raise KeyboardInterrupt
            return replace(tmp, path)

        points = dict(
            copy=lambda: unittest.mock.patch.object(generation.shutil, "copytree", killed_copy),
            copied=lambda: unittest.mock.patch.object(generation, "set_current", side_effect=KeyboardInterrupt),
            swap=lambda: unittest.mock.patch.object(generation.os, "replace", side_effect=KeyboardInterrupt),
            current=lambda: unittest.mock.patch.object(generation, "history", side_effect=KeyboardInterrupt),
            writing=lambda: unittest.mock.patch.object(generation.distributed, "replace", history_replaced),
        )
        for point, patch in points.items():
            with self.subTest(point), tempfile.TemporaryDirectory() as tmp:
                root = self.case.bootstrap_root(Path(tmp))
                with patch(), self.assertRaises(KeyboardInterrupt):
                    self.bootstrap(root)
                self.assertFalse((root / "champions" / "history.json").exists())
                cut_short = point in ("current", "writing")  # gen0 current, its row not written
                kind = generation.plan_champion(root)[0]
                self.assertEqual(kind, "current" if cut_short else "bootstrap")
                plan = generation.plan_bootstrap_row(root) if kind != "bootstrap" else None
                if cut_short:
                    self.assertEqual(plan[0], "write")
                    self.assertIn("a bootstrap cut short after making gen0 current, before its history row", plan[1])
                logs, warned = self.bootstrap(root)
                self.assertEqual(snapshot(root), once, "the row once, the same row: as one run leaves the root")
                if cut_short:
                    self.assertEqual(logs, [generation.bootstrap_row_line(plan)])
                    self.assertTrue(logs[0].startswith("champion: gen0; "))
                self.assertEqual(warned, [], "a bootstrap finished is no warning")
                # Run again: healthy, nothing said or written.
                self.assertIsNone(generation.plan_bootstrap_row(root))
                self.assertEqual(self.bootstrap(root, at="T2"), ([], []))
                self.assertEqual(snapshot(root), once)

    def shifted(self, tmp: Path) -> Path:
        """A line whose bootstrap was cut short before its row and run on by the driver before #3834: gen1 promoted,
        gen2 rejected, and no bootstrap row - every promotion counted one fewer."""
        root = line_root(tmp)
        path = root / "champions" / "history.json"
        path.write_text(json.dumps(self.history(root)[1:], indent=1))
        return root

    def test_a_history_run_on_without_the_row_is_given_it_back_first_loudly(self):
        with tempfile.TemporaryDirectory() as tmp:
            line = line_root(Path(tmp) / "healthy")
            healthy = [generation.promotions(line, n) for n in (0, 1, 2)]
            root = self.shifted(Path(tmp) / "shifted")
            rows = self.history(root)
            self.assertEqual([generation.promotions(root, n) for n in (0, 1, 2)], [h - 1 for h in healthy])
            kind, why = generation.plan_bootstrap_row(root)
            self.assertEqual(kind, "restore")
            self.assertIn("has no bootstrap row, yet its first row (generation 1) was played against gen0", why)
            self.assertIn("A run writes the row first in the history", why)
            logs, warned = self.bootstrap(root)
            self.assertEqual((logs, warned), ([f"WARNING: {why}"], [why]))
            restored = self.history(root)
            self.assertEqual(restored[1:], rows, "every other row as it was")
            self.assertEqual({k: v for k, v in restored[0].items() if k != "restored"}, generation.bootstrap_entry("T1"))
            self.assertIn("when gen0 was bootstrapped is not known", restored[0]["restored"])
            self.assertEqual([generation.promotions(root, n) for n in (0, 1, 2)], healthy, "counted as a healthy root's")
            # Once: the next run finds it, by what it holds.
            before = snapshot(root)
            self.assertEqual(self.bootstrap(root, at="T2"), ([], []))
            self.assertEqual(snapshot(root), before)

    def test_a_lost_current_on_a_history_without_the_row_is_repaired_to_gen0_and_the_row_given_back(self):
        # Before #3834 the repair found "no accepted row" (gen1 rejected against gen0, no bootstrap row) and stopped.
        with tempfile.TemporaryDirectory() as tmp:
            root = self.case.bootstrap_root(Path(tmp))
            self.bootstrap(root)
            (root / "gen1").mkdir()
            (root / "gen1" / "generation.json").write_text(json.dumps(dict(
                generation=1, finished="then", stages=dict(promote=dict(done=True, accepted=False, champion="gen0")))))
            path = root / "champions" / "history.json"
            path.write_text(json.dumps([dict(generation=1, accepted=False, against="gen0")], indent=1))
            generation._unlink(root / "champions" / "current")
            kind, found, repair = generation.plan_champion(root)
            self.assertEqual((kind, found.name), ("repair", "gen0"))
            row = generation.plan_bootstrap_row(root)
            self.assertEqual(row[0], "restore")
            logs, warned = self.bootstrap(root)
            self.assertEqual(logs, [f"WARNING: {repair}", f"WARNING: {row[1]}"])
            self.assertEqual(warned, [repair, row[1]])
            self.assertEqual(generation.champion(root), (root / "champions" / "gen0").resolve())
            self.assertEqual([(r["generation"], r["accepted"]) for r in self.history(root)], [(0, True), (1, False)])

    def test_a_history_that_does_not_agree_stops_and_changes_nothing(self):
        def removed(root):
            (root / "champions" / "history.json").unlink()
            return "history.json is missing, yet this root has had promotions decided", "restore it from a backup"

        def emptied(root):
            (root / "champions" / "history.json").write_text("[]")
            return "history.json has no rows, yet this root has had promotions decided", "restore it from a backup"

        def recorded_only(root):
            # A root that never promoted (gen1 rejected, recorded) and whose history was removed: gen0 is current and
            # champions/ holds nothing else, but the record says a gate was decided.
            shutil.rmtree(root / "champions" / "gen1")
            generation.set_current(root, "gen0")
            (root / "champions" / "history.json").unlink()
            return f"{root / 'gen1' / 'generation.json'}'s promote stage", "restore it from a backup"

        def against_another(root):
            rows = self.history(root)[1:]
            rows[0]["against"] = "gen7"
            (root / "champions" / "history.json").write_text(json.dumps(rows))
            return "its first row (generation 1) was played against gen7, not gen0", "put {\"generation\": 0"

        def no_gen0(root):
            (root / "champions" / "history.json").write_text(json.dumps(self.history(root)[1:]))
            shutil.rmtree(root / "champions" / "gen0")
            return "gen0, the champion a bootstrap makes, is not there", "put {\"generation\": 0"

        def unreadable(root):
            (root / "champions" / "history.json").write_text("[{")
            return "cannot be read", "restore it from a backup, or write it back"

        for spoil in (removed, emptied, recorded_only, against_another, no_gen0, unreadable):
            with self.subTest(spoil.__name__), tempfile.TemporaryDirectory() as tmp:
                root = line_root(Path(tmp))
                said, todo = spoil(root)
                self.assertEqual(generation.plan_champion(root)[0], "current")
                before = snapshot(root)
                for check in (generation.plan_bootstrap_row, generation.bootstrap):
                    with self.assertRaises(SystemExit) as caught:
                        check(root)
                    why = str(caught.exception.code)
                    self.assertIn(said, why)
                    first = why.splitlines()[0]
                    self.assertIn(todo, first, "what to do, in the line a held loop shows")
                    self.assertIn("then run again", first)
                    self.assertIn("Nothing was changed", why)
                self.assertEqual(snapshot(root), before)


class PromoteAgainTest(unittest.TestCase):
    """Issue #3832: a promote stage run again after an interruption writes its history row once, the same row."""

    case = GenerationTest("test_a_finished_gate_in_the_log_is_recorded_and_promoted")

    def promote(self, root: Path, accept: str = "sprt", at: str = "T1") -> str:
        out = io.StringIO()
        with unittest.mock.patch.object(generation, "now", return_value=at), contextlib.redirect_stdout(out):
            generation.main(["--root", str(root), "--generation", "2", "--no-build", "--decks-dir", "", "--accept", accept,
                             "--no-mine"])
        return out.getvalue()

    def killed(self, root: Path, point: str, accept: str = "sprt"):
        """The promote stage run with `accept`, killed at `point`."""
        replace, put = generation.distributed.replace, generation.Record.put

        def history_replaced(tmp, path):
            if Path(path).name == "history.json":
                raise KeyboardInterrupt
            return replace(tmp, path)

        def recorded(rec, stage, seconds, **numbers):
            if stage == "promote":
                raise KeyboardInterrupt
            return put(rec, stage, seconds, **numbers)

        patches = dict(
            copy=unittest.mock.patch.object(generation, "copy_whole", side_effect=KeyboardInterrupt),
            copied=unittest.mock.patch.object(generation, "set_current", side_effect=KeyboardInterrupt),
            current=unittest.mock.patch.object(generation, "history", side_effect=KeyboardInterrupt),
            writing=unittest.mock.patch.object(generation.distributed, "replace", history_replaced),
            row=unittest.mock.patch.object(generation.Record, "put", recorded),
        )
        with patches[point], self.assertRaises(KeyboardInterrupt):
            self.promote(root, accept)

    def end(self, root: Path) -> tuple:
        champions = root / "champions"
        record = json.loads((root / "gen2" / "generation.json").read_text())
        return ((champions / "history.json").read_bytes(), (champions / "gen2" / "CHAMPION.json").read_bytes(),
                generation.champion(root).name, record["stages"]["promote"]["accepted"],
                sorted(p.name for p in champions.iterdir()))

    def test_run_again_after_any_point_it_ends_as_one_run_would(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = self.case.gated_root(Path(tmp))
            self.promote(root)
            once = self.end(root)
            self.assertEqual([r["generation"] for r in json.loads(once[0])], [0, 2])
        for point in ("copied", "current", "writing", "row"):
            with self.subTest(point), tempfile.TemporaryDirectory() as tmp:
                root = self.case.gated_root(Path(tmp))
                self.killed(root, point)
                rows = json.loads((root / "champions" / "history.json").read_text()) \
                    if (root / "champions" / "history.json").exists() else []
                self.assertEqual(len(rows), 2 if point == "row" else 1)
                out = self.promote(root, at="T2")
                self.assertEqual(self.end(root)[:4], once[:4], "one row, the same row (its time the first run's)")
                self.assertEqual(generation.champion(root), (root / "champions" / "gen2").resolve())
                self.assertEqual(self.end(root)[4], ["current", "gen0", "gen2", "history.json"])
                self.assertEqual("not written again" in out, point == "row")

    def test_run_again_to_another_decision_it_stops_and_changes_nothing(self):
        history = "in champions/history.json"
        copy = "in champions/gen2/CHAMPION.json"
        remove_copy = "make champions/current name gen0 again and remove champions/gen2"
        remove_row = "take gen2's row out of champions/history.json"

        def rejected_row(root):
            # Rejected under one rule (killed before its record), run again under one that accepts.
            self.killed(root, "copy")  # the gate recorded, nothing promoted
            self.killed(root, "row", accept="sprt-paired")
            return "sprt", history, "accepted, rule", f"to keep this run's, {remove_row} by hand"

        def accepted_copy(root):
            # Promoted under one rule (its copy whole, not yet current), run again under one that rejects.
            self.killed(root, "copied")
            return "sprt-paired", copy, "accepted, rule", f"to keep this run's, {remove_copy} by hand"

        def accepted_row(root):
            # The review's probe: promoted under one rule, killed after its row, resumed under one that rejects.
            self.killed(root, "row")
            return "sprt-paired", copy, "accepted, rule", f"to keep this run's, {remove_copy} and {remove_row} by hand"

        def hand_edit(root):
            self.killed(root, "row")
            path = root / "champions" / "history.json"
            rows = json.loads(path.read_text())
            rows[-1]["note"] = "a person's"
            path.write_text(json.dumps(rows))
            return "sprt", history, "note", f"to keep this run's, {remove_copy} and {remove_row} by hand"

        for make in (rejected_row, accepted_copy, accepted_row, hand_edit):
            with self.subTest(make.__name__), tempfile.TemporaryDirectory() as tmp:
                root = self.case.gated_root(Path(tmp))
                accept, where, differs, keep = make(root)
                before, champions = snapshot(root), snapshot(root / "champions")
                # The preflight and a plain dry run foresee the stop, in its words, writing nothing; then the real run
                # stops with it (at its own preflight, before anything is run).
                for flags in (["--preflight"], ["--dry-run"], []):
                    with self.subTest(flags=flags), unittest.mock.patch.object(generation, "now", return_value="T2"), \
                            contextlib.redirect_stdout(io.StringIO()), self.assertRaises(SystemExit) as caught:
                        generation.main(["--root", str(root), "--generation", "2", "--no-build", "--decks-dir", "",
                                         "--accept", accept, "--no-mine", *flags])
                    why = str(caught.exception.code)
                    first = why.splitlines()[1 if why.startswith("preflight failed") else 0].removeprefix("  - ")
                    self.assertIn(f"gen2's promote stage finds another decision on its gate {where}", first)
                    self.assertIn(f"differing in {differs}: nothing was changed", first)
                    self.assertIn(keep, first, "what to do, in the line a held loop shows")
                    self.assertIn('"accepted": true', why)
                    self.assertIn('"accepted": false' if make is not hand_edit else '"note": "a person\'s"', why)
                    if flags:
                        self.assertEqual(snapshot(root), before, "a dry run writes nothing")
                    else:
                        self.assertTrue(why.startswith("preflight failed; nothing was run"))
                        self.assertEqual(snapshot(root / "champions"), champions)
                        record = json.loads((root / "gen2" / "generation.json").read_text())
                        self.assertNotIn("promote", record["stages"])
                # Without the preflight, the stage itself stops in the same words.
                with self.assertRaises(SystemExit) as caught:
                    out = io.StringIO()
                    with unittest.mock.patch.object(generation, "now", return_value="T2"), contextlib.redirect_stdout(out):
                        generation.main(["--root", str(root), "--generation", "2", "--no-build", "--decks-dir", "",
                                         "--accept", accept, "--no-mine", "--no-preflight"])
                self.assertIn(first, str(caught.exception.code))
                self.assertEqual(snapshot(root / "champions"), champions)

    def test_a_retrained_generations_set_aside_rows_are_not_its_own(self):
        def gate(share):
            return dict(done=True, verdict="H0" if share < 0.5 else "H1", share=share, margin=0.02, games=100,
                        pentanomial=[1, 2, 3, 2, 1])

        def row(g, accepted, **more):
            return dict(generation=1, accepted=accepted, rule="sprt", **{k: g.get(k) for k in generation.GATE_FIELDS},
                        against="gen0", at="then", **more)

        first, second = gate(0.48), gate(0.56)
        attempts = [dict(reason="value overfit", stages=dict(gate=first, promote=dict(done=True, accepted=False,
                                                                                         champion="gen0", rule="sprt")))]
        this = row(second, True)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "champions").mkdir()
            boot = dict(generation=0, accepted=True, verdict="bootstrap")
            for rows, found in (
                    ([boot, row(first, False)], None),                          # the set-aside attempt's row
                    ([boot, row(first, False), row(first, False)], None),       # written twice by the code before
                    ([boot, row(first, False), dict(this, at="now")], dict(this, at="now")),  # this attempt's, again
                    ([boot, row(first, False), this, this], this)):              # twice already: tolerated, not added
                with self.subTest(len(rows)):
                    (root / "champions" / "history.json").write_text(json.dumps(rows))
                    self.assertEqual(generation.written_promotion(root, dict(this, at="later"), attempts), (found, None))
            # A row of the generation no attempt accounts for (here: the first attempt's, with no attempt set aside).
            (root / "champions" / "history.json").write_text(json.dumps([boot, row(first, False)]))
            self.assertEqual(generation.written_promotion(root, this, []), (None, row(first, False)))

    def test_history_is_written_whole_and_as_before(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "champions").mkdir()
            # As the plain writer before it wrote it (lines ending as the platform's do: CRLF on Windows), so a root's
            # history - and its generation records and ladder.json - keep their bytes across the change, never
            # rewritten in other line endings on a root written partly before it.
            rows = [dict(generation=0, accepted=True, verdict="bootstrap", at="then")]
            (root / "expected.json").write_text(json.dumps(rows, indent=1), encoding="utf-8")
            generation.history(root, rows[0])
            path = root / "champions" / "history.json"
            self.assertEqual(path.read_bytes(), (root / "expected.json").read_bytes(), "byte for byte as before")
            # `write_atomic`'s other callers write LF, as ever.
            generation.distributed.write_atomic(root / "lf.txt", "a\nb\n")
            self.assertEqual((root / "lf.txt").read_bytes(), b"a\nb\n")
            # Killed as it renames the new history into place: the old one is there whole.
            with unittest.mock.patch.object(generation.distributed, "replace", side_effect=KeyboardInterrupt), \
                    self.assertRaises(KeyboardInterrupt):
                generation.history(root, dict(generation=1, accepted=False))
            self.assertEqual(json.loads(path.read_text()), rows)
            generation.history(root, dict(generation=1, accepted=False))
            self.assertEqual([r["generation"] for r in json.loads(path.read_text())], [0, 1])
            self.assertFalse(path.with_name("history.json.tmp").exists())


class CopyWholeTest(unittest.TestCase):
    def tree(self, tmp: Path) -> tuple[Path, Path]:
        src, dest = tmp / "models" / "gen2", tmp / "champions" / "gen2"
        (src / "train").mkdir(parents=True)
        (src / "manifest.json").write_text("new")
        (src / "model.onnx").write_bytes(b"onnx" * 100)
        (src / "train" / "checkpoint.pt").write_bytes(b"pt" * 100)
        dest.mkdir(parents=True)
        (dest / "manifest.json").write_text("old")
        return src, dest

    def test_a_copy_there_is_removed_only_once_the_new_one_is_whole(self):
        copytree = shutil.copytree

        def killed(src, dst, **kw):
            def copy(s, d, **k):
                if Path(s).name == "model.onnx":
                    raise KeyboardInterrupt
                return shutil.copy2(s, d, **k)

            return copytree(src, dst, copy_function=copy, **kw)

        with tempfile.TemporaryDirectory() as tmp:
            src, dest = self.tree(Path(tmp))
            # Killed in the copy: the old copy is as it was.
            with unittest.mock.patch.object(generation.shutil, "copytree", killed), self.assertRaises(KeyboardInterrupt):
                generation.copy_whole(src, dest, {"CHAMPION.json": "{}"}, replace=True)
            self.assertEqual([p.name for p in dest.iterdir()], ["manifest.json"])
            self.assertEqual((dest / "manifest.json").read_text(), "old")
            # The source gone (a model retired, a copy that fails): the old copy is as it was.
            with self.assertRaises(FileNotFoundError):
                generation.copy_whole(src.with_name("gen9"), dest, replace=True)
            self.assertEqual((dest / "manifest.json").read_text(), "old")
            # Killed after the old copy was removed, before the rename: the new one is whole in DEST.tmp, and the next
            # copy makes it again.
            with unittest.mock.patch.object(generation, "rename_retrying", side_effect=KeyboardInterrupt), \
                    self.assertRaises(KeyboardInterrupt):
                generation.copy_whole(src, dest, {"CHAMPION.json": "{}"}, replace=True)
            self.assertFalse(dest.exists())
            self.assertTrue(generation.same_tree(src, dest.with_name("gen2.tmp"), ignore=("CHAMPION.json",)))
            generation.copy_whole(src, dest, {"CHAMPION.json": "{}"}, replace=True)
            self.assertTrue(generation.same_tree(src, dest, ignore=("CHAMPION.json",)))
            self.assertEqual((dest / "CHAMPION.json").read_text(), "{}")
            self.assertFalse(dest.with_name("gen2.tmp").exists())

    def test_a_rename_refused_while_a_file_is_held_is_tried_again_then_fails_loudly(self):
        real = os.rename
        for refusals, ok in ((2, True), (99, False)):
            with self.subTest(refusals=refusals), tempfile.TemporaryDirectory() as tmp:
                src, dest = self.tree(Path(tmp))
                shutil.rmtree(dest)
                left, waited = [refusals], []

                def rename(a, b):
                    if Path(a).name == "gen2.tmp" and left[0] > 0:
                        left[0] -= 1
                        raise PermissionError(32, "The process cannot access the file because it is being used by another process")
                    return real(a, b)

                with unittest.mock.patch.object(generation.os, "rename", rename), \
                        unittest.mock.patch.object(generation, "pause", waited.append):
                    if ok:
                        generation.copy_whole(src, dest)
                    else:
                        with self.assertRaises(SystemExit) as caught:
                            generation.copy_whole(src, dest)
                if ok:
                    self.assertEqual(waited, [0.1, 0.25])
                    self.assertTrue(generation.same_tree(src, dest))
                else:
                    self.assertEqual(waited, list(generation.RENAME_WAITS))
                    why = str(caught.exception.code)
                    self.assertIn(f"{dest.with_name('gen2.tmp')} could not be renamed to {dest}, tried 6 times", why)
                    self.assertIn("being used by another process", why)
                    self.assertFalse(dest.exists())
                    self.assertTrue(generation.same_tree(src, dest.with_name("gen2.tmp")), "the whole copy kept")


if __name__ == "__main__":
    unittest.main()
