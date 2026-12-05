"""Tests of how card-check.py settles a mutate survivor, on a scratch tree and ledger (never the shared one):

    python -m unittest tools/maintenance/test_card_check.py
"""

import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
import warnings

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("card_check", os.path.join(HERE, "card-check.py"))
card_check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(card_check)

CARD = "crates/cantrip-cards/src/cards/alpha.rs"
END_SENTENCE = f"SURVIVED {CARD}:5: call left out\n    was: g.end_sentence();\n    now: \n"
BASE_SIZE = f"SURVIVED {CARD}:9: 0 as 1\n    was: power: 0,\n    now: power: 1,\n"
EXTRA = f"SURVIVED {CARD}:7: 1 as 2\n    was: draw(1);\n    now: draw(2);\n"


def mutate_output(*survived):
    made = "".join(f"[{i}/4] {s.split(' ', 1)[1].split(chr(10))[0]}: SURVIVED\n" for i, s in enumerate(survived, 1))
    return (0 if not survived else 1,
            f"the unchanged card first: its scenarios must pass\n{made}[4/4] {CARD}:3 1 as 0: caught\n\n"
            f"1 caught, {len(survived)} survived, 0 did not build (0.1 min); {CARD} restored\n" + "".join(survived)
            + "\nEach survivor is an expectation missing - or a change that means the same thing (say so in the report).\n")


class Settle(unittest.TestCase):
    def setUp(self):
        warnings.simplefilter("ignore", ResourceWarning)  # the tool reads files with a bare open(...).read()
        self.tree = tempfile.TemporaryDirectory()
        self.addCleanup(self.tree.cleanup)
        root = self.tree.name
        for rel, text in ((CARD, "fn resolve(g: &mut Game) {}\n"), ("content/mtg/cards/alpha.json", "{}\n"),
                          ("scenarios/alpha-does-it.cantrip", "[Bot1 Deck]\nAlpha\n[Actions]\n"),
                          ("scenarios/other.cantrip", "[Bot1 Deck]\nBeta\n[Actions]\n")):
            os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
            with open(os.path.join(root, rel), "w", encoding="utf-8", newline="\n") as f:
                f.write(text)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        saved = card_check.ROOT, card_check.COMMON, card_check.run_tool, list(card_check._ENGINE)
        self.addCleanup(self.restore, saved)
        card_check.ROOT, card_check.COMMON = root, os.path.join(root, ".git")
        card_check._ENGINE[:] = ["engine"]
        card_check._FILES.clear()
        self.output = mutate_output(END_SENTENCE, BASE_SIZE)
        card_check.run_tool = lambda command: self.output

    def restore(self, saved):
        card_check.ROOT, card_check.COMMON, card_check.run_tool, card_check._ENGINE[:] = saved
        card_check._FILES.clear()

    def call(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            try:
                code = card_check.main(list(argv))
            except SystemExit as e:
                code = e.code
        return code, out.getvalue()

    def mutate_line(self):
        return next(l for l in self.call("status", "Alpha")[1].splitlines() if " mutate:" in l)

    def edit(self, rel, text):
        with open(os.path.join(self.tree.name, rel), "a", encoding="utf-8") as f:
            f.write(text)

    def settle(self, mutant, by="reviewer"):
        return self.call("settle", "Alpha", "--mutant", mutant, "--why", "nothing observes it", "--by", by)

    def test_mutate_is_clean_once_every_survivor_is_settled_by_the_reviewer(self):
        self.assertEqual(self.call("run", "Alpha", "mutate")[0], 1)
        self.assertIn("NOT OK", self.mutate_line())
        self.assertIn("0 of 2 survivor(s) settled", self.mutate_line())
        self.assertEqual(self.settle("end_sentence")[0], 0)
        self.assertIn("NOT OK", self.mutate_line())
        self.assertEqual(self.settle("power: 1", by="author")[0], 0)
        status = self.call("status", "Alpha")[1]
        self.assertIn("NOT OK", self.mutate_line())
        self.assertIn("proposed by author, not settled", status)
        self.assertEqual(self.settle(f"{CARD}:9:")[0], 0)
        status = self.call("status", "Alpha")[1]
        self.assertIn("CLEAN", self.mutate_line())
        self.assertIn("2 of 2 survivor(s) settled", self.mutate_line())
        self.assertIn(f"settled by reviewer: {CARD}:5: call left out | was: g.end_sentence();", status)
        self.assertNotIn("proposed", status)
        self.assertIn("CLEAN since", self.call("run", "Alpha", "mutate")[1])

    def test_a_mutant_matching_no_survivor_or_several_is_refused(self):
        self.call("run", "Alpha", "mutate")
        code, out = self.settle("no such mutant")
        self.assertEqual(code, 2)
        self.assertIn("0 survivors", out)
        code, out = self.settle(CARD)
        self.assertEqual(code, 2)
        self.assertIn("2 survivors", out)
        self.assertNotIn("settled", json.dumps(card_check.load("Alpha")))

    def test_nothing_is_settled_without_a_mutate_run_on_these_files(self):
        self.assertEqual(self.settle("end_sentence")[0], 2)
        self.call("run", "Alpha", "mutate")
        self.edit(CARD, "// edited\n")
        self.assertEqual(self.settle("end_sentence")[0], 2)

    def settled_both(self):
        self.call("run", "Alpha", "mutate")
        self.settle("end_sentence")
        self.settle("power: 1")
        self.assertIn("CLEAN", self.mutate_line())

    def test_editing_the_card_makes_it_dirty_with_its_settlements(self):
        self.settled_both()
        self.edit(CARD, "// edited\n")
        self.assertIn("DIRTY", self.mutate_line())
        self.call("run", "Alpha", "mutate")
        self.assertIn("NOT OK", self.mutate_line())
        self.assertIn("DIRTY - the card's file or JSON changed", self.call("status", "Alpha")[1])

    def test_editing_a_scenario_makes_it_dirty_with_its_settlements(self):
        self.settled_both()
        self.edit("scenarios/alpha-does-it.cantrip", "[Expect]\nBot1.Life 20\n")
        self.assertIn("DIRTY", self.mutate_line())
        self.call("run", "Alpha", "mutate")
        self.assertIn("NOT OK", self.mutate_line())

    def test_the_same_survivor_stays_settled_and_a_new_one_inherits_nothing(self):
        self.settled_both()
        self.assertEqual(self.call("run", "Alpha", "mutate", "--again")[0], 0)
        self.assertIn("CLEAN", self.mutate_line())
        self.output = mutate_output(END_SENTENCE, BASE_SIZE, EXTRA)
        self.assertEqual(self.call("run", "Alpha", "mutate", "--again")[0], 1)
        self.assertIn("NOT OK", self.mutate_line())
        self.assertIn("2 of 3 survivor(s) settled", self.mutate_line())
        self.assertIn(f"SURVIVED, not settled: {CARD}:7: 1 as 2", self.call("status", "Alpha")[1])


if __name__ == "__main__":
    unittest.main()
