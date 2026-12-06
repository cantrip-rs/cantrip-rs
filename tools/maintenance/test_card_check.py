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

    def test_note_settle_and_drop_print_once_the_ledger_lock_is_let_go(self):
        lock = card_check.ledger_path("Alpha") + ".lock"

        class Watch(io.StringIO):
            """Output that keeps every line written while the ledger's lock is held."""
            locked = []

            def write(self, s):
                fd = card_check.try_lock(lock)
                if fd is None:
                    self.locked.append(s)
                else:
                    card_check.unlock(fd)
                return super().write(s)

        def call(*argv):
            out = Watch()
            with contextlib.redirect_stdout(out):
                code = card_check.main(list(argv))
            return code, out.getvalue()
        self.call("run", "Alpha", "mutate")
        self.assertEqual(call("note", "Alpha", "read it")[1], "noted\n")
        self.settle("end_sentence")
        self.edit(CARD, "// edited\n")
        self.call("run", "Alpha", "mutate")
        out = call("settle", "Alpha", "--mutant", "power: 1", "--why", "nothing observes it", "--by", "reviewer")[1]
        self.assertIn("dropped (made before an edit)", out)
        self.assertIn("dropped (written before an edit): read it\nnoted", call("note", "Alpha", "--replace", "still")[1])
        self.assertEqual(call("drop", "Alpha", "--note", "no such note", "--why", "w"),
                         (2, "0 notes match 'no such note'; name exactly one:\n"))
        self.assertEqual(call("drop", "Alpha", "--note", "still", "--why", "wrong")[1], "dropped: still\n")
        self.assertEqual(Watch.locked, [])


CAUGHT = ((3, 1, ["alpha-does-it"], "3 pass, 1 fail"), "  FAIL alpha-does-it: Bot1.Life 20, was 17\n")
SHARED = "crates/cantrip-mechanics/src/effects.rs"


class Breaks(unittest.TestCase):
    """Breaks made on a scratch tree, the scenarios played by a fake: the file is broken, played, and restored."""

    def setUp(self):
        warnings.simplefilter("ignore", ResourceWarning)
        self.tree = tempfile.TemporaryDirectory()
        self.addCleanup(self.tree.cleanup)
        root = self.tree.name
        for rel, text in ((CARD, "fn resolve(g: &mut Game) { g.draw(you, 1); }\n"),
                          ("content/mtg/cards/alpha.json", "{}\n"), (SHARED, "pub fn any_creature() -> bool { true }\n"),
                          ("scenarios/alpha-does-it.cantrip", "[Bot1 Deck]\nAlpha\n[Actions]\n")):
            os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
            with open(os.path.join(root, rel), "w", encoding="utf-8", newline="\n") as f:
                f.write(text)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        names = ("ROOT", "COMMON", "play_few", "_put", "RESTORE_WAIT")
        saved = {n: getattr(card_check, n) for n in names}, list(card_check._ENGINE)
        self.addCleanup(self.restore, saved)
        card_check.ROOT, card_check.COMMON = root, os.path.join(root, ".git")
        card_check._ENGINE[:] = ["engine"]
        card_check._FILES.clear()
        card_check.RESTORE_WAIT = 0
        self.played = []  # the file's text each time the scenarios were played
        card_check.play_few = self.play

    def restore(self, saved):
        names, engine = saved
        for n, v in names.items():
            setattr(card_check, n, v)
        card_check._ENGINE[:] = engine
        card_check._FILES.clear()

    def play(self, card):
        self.played.append(self.read(SHARED) + self.read(CARD))
        return CAUGHT

    def read(self, rel):
        with open(os.path.join(self.tree.name, rel), encoding="utf-8") as f:
            return f.read()

    def call(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            try:
                code = card_check.main(list(argv))
            except SystemExit as e:
                code = e.code
        return code, out.getvalue()

    def break_shared(self):
        return self.call("break", "Alpha", "--in", os.path.join(self.tree.name, SHARED), "--old", "true",
                         "--new", "false", "--what", "filter widened")

    def failing_put(self, fail):
        """`_put` that fails on the calls `fail` says (by its count, from 1), as a locked file does."""
        real, calls = card_check._put, []

        def put(path, data):
            calls.append(path)
            if fail(len(calls)):
                raise OSError(22, "Invalid argument")
            real(path, data)
        card_check._put = put
        return calls

    def held(self):
        folder = card_check.unrestored_dir()
        return sorted(os.listdir(folder)) if os.path.isdir(folder) else []

    def test_a_restore_that_fails_once_is_tried_again_and_read_back(self):
        calls = self.failing_put(lambda n: n == 2)  # the break is written; the first restore fails
        code, out = self.break_shared()
        self.assertEqual(code, 0, out)
        self.assertEqual(len(calls), 3)
        self.assertIn("false", self.played[0])
        self.assertEqual(self.read(SHARED), "pub fn any_creature() -> bool { true }\n")
        self.assertEqual(self.held(), [])
        self.assertEqual([b["result"] for b in card_check.load("Alpha")["breaks"]], ["caught"])

    def test_a_restore_that_never_succeeds_stops_loudly_records_nothing_and_keeps_the_original(self):
        self.failing_put(lambda n: n >= 2)
        code, out = self.break_shared()
        self.assertEqual(code, 4)
        self.assertIn("RESTORE FAILED", out)
        self.assertIn(os.path.normpath(os.path.join(self.tree.name, SHARED)), out)
        self.assertIn("filter widened", out)
        self.assertEqual(card_check.load("Alpha")["breaks"], [])
        originals = [n for n in self.held() if n.endswith(".original")]
        self.assertEqual(len(originals), 1)
        with open(os.path.join(card_check.unrestored_dir(), originals[0]), encoding="utf-8") as f:
            self.assertEqual(f.read(), "pub fn any_creature() -> bool { true }\n")
        self.assertIn(originals[0], out)
        # Every later call refuses while the file cannot be put back ...
        for argv in (("status", "Alpha"), ("run", "Alpha", "lint"), ("wait", "Alpha", "breaks")):
            code, out = self.call(*argv)
            self.assertEqual(code, 4, argv)
            self.assertIn("RESTORE FAILED", out)
        # ... and the first that can write it restores it and goes on.
        card_check._put = self.restore_put
        code, out = self.call("status", "Alpha")
        self.assertEqual(code, 0, out)
        self.assertIn(f"restored {SHARED}", out)
        self.assertEqual(self.read(SHARED), "pub fn any_creature() -> bool { true }\n")
        self.assertEqual(self.held(), [])

    @staticmethod
    def restore_put(path, data):
        with open(path, "wb") as f:
            f.write(data)

    def left_by_a_killed_run(self, pid):
        """The state a run killed between break and restore leaves: the original held, the break on disk."""
        path = os.path.join(self.tree.name, SHARED)
        with open(path, "rb") as f:
            original = f.read()
        broken = original.replace(b"true", b"false")
        held = card_check.hold_original("Alpha", path, "filter widened", original, broken)
        with open(held, encoding="utf-8") as f:
            record = json.load(f)
        record["pid"], record["started"] = pid, None
        with open(held, "w", encoding="utf-8") as f:
            json.dump(record, f)
        with open(path, "wb") as f:
            f.write(broken)
        return held

    def dead_pid(self):
        done = subprocess.run([sys.executable, "-c", "import os; print(os.getpid())"], capture_output=True, text=True)
        return int(done.stdout)

    def test_a_break_a_killed_run_left_is_restored_by_the_next_call(self):
        self.left_by_a_killed_run(self.dead_pid())
        scratch = os.path.join(self.tree.name, SHARED) + ".card-check-tmp"  # killed inside a write
        with open(scratch, "w", encoding="utf-8") as f:
            f.write("pub fn")
        code, out = self.call("status", "Alpha")
        self.assertEqual(code, 0, out)
        self.assertFalse(os.path.exists(scratch))
        self.assertIn(f"restored {SHARED}: the break \"filter widened\"", out)
        self.assertEqual(self.read(SHARED), "pub fn any_creature() -> bool { true }\n")
        self.assertEqual(self.held(), [])

    def test_a_record_whose_file_was_restored_already_just_goes(self):
        held = self.left_by_a_killed_run(self.dead_pid())
        with open(os.path.join(self.tree.name, SHARED), "w", encoding="utf-8", newline="\n") as f:
            f.write("pub fn any_creature() -> bool { true }\n")
        code, out = self.call("restore")
        self.assertEqual((code, out.strip()), (0, "no break is left in this worktree"))
        self.assertFalse(os.path.exists(held))

    def test_a_file_changed_since_the_break_is_refused_until_put_right_by_hand(self):
        self.left_by_a_killed_run(self.dead_pid())
        with open(os.path.join(self.tree.name, SHARED), "a", encoding="utf-8") as f:
            f.write("// edited after\n")
        code, out = self.break_shared()
        self.assertEqual(code, 4)
        self.assertIn("holds neither its text from before", out)
        self.assertIn(f"restore --keep \"{SHARED}\"", out)
        self.assertEqual(self.played, [])
        self.assertEqual(self.call("restore", "--keep", SHARED)[0], 0)
        self.assertEqual(self.held(), [])
        self.assertIn("// edited after", self.read(SHARED))  # --keep leaves the file as it was put right
        self.assertEqual(self.call("status", "Alpha")[0], 0)

    def test_a_record_naming_a_process_that_started_at_another_time_is_a_killed_run(self):
        sleeper = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
        self.addCleanup(sleeper.wait)
        self.addCleanup(sleeper.kill)
        held = self.left_by_a_killed_run(sleeper.pid)  # its id given to another process since: a start time that differs
        with open(held, encoding="utf-8") as f:
            record = json.load(f)
        record["started"] = (card_check.process_started(sleeper.pid) or 0) + 1
        with open(held, "w", encoding="utf-8") as f:
            json.dump(record, f)
        code, out = self.call("run", "Alpha", "lint")
        self.assertNotEqual(code, 5, out)
        self.assertIn(f"restored {SHARED}", out)
        self.assertEqual(self.read(SHARED), "pub fn any_creature() -> bool { true }\n")

    def test_another_worktrees_break_of_the_same_file_is_left_to_it(self):
        other = tempfile.TemporaryDirectory()
        self.addCleanup(other.cleanup)
        path = os.path.join(other.name, SHARED)
        os.makedirs(os.path.dirname(path))
        with open(path, "wb") as f:
            f.write(b"pub fn any_creature() -> bool { false }\n")  # broken, by a run there that was killed
        root, card_check.ROOT = card_check.ROOT, other.name
        try:
            theirs = card_check.hold_original("Alpha", path, "filter widened", b"pub fn any_creature() -> bool { true }\n",
                                              b"pub fn any_creature() -> bool { false }\n")
        finally:
            card_check.ROOT = root
        with open(theirs, encoding="utf-8") as f:
            record = json.load(f)
        record["pid"], record["started"] = self.dead_pid(), None
        with open(theirs, "w", encoding="utf-8") as f:
            json.dump(record, f)
        code, out = self.break_shared()  # the same file of this worktree: its own record, not theirs
        self.assertEqual(code, 0, out)
        self.assertEqual(self.read(SHARED), "pub fn any_creature() -> bool { true }\n")
        self.assertEqual(self.call("restore"), (0, "no break is left in this worktree\n"))
        self.assertTrue(os.path.exists(theirs))  # neither restored nor dropped from here
        with open(path, encoding="utf-8") as f:
            self.assertIn("false", f.read())

    def test_a_break_under_way_in_another_run_is_waited_for_not_restored(self):
        sleeper = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
        self.addCleanup(sleeper.wait)
        self.addCleanup(sleeper.kill)
        held = self.left_by_a_killed_run(sleeper.pid)
        for argv in (("break", "Alpha", "--in", SHARED, "--old", "x", "--new", "y", "--what", "w"),
                     ("run", "Alpha", "lint"), ("note", "Alpha", "read it")):
            code, out = self.call(*argv)
            self.assertEqual(code, 5, argv)
            self.assertIn(f"a break is under way in {SHARED}", out)
        code, out = self.call("status", "Alpha")
        self.assertEqual(code, 0)
        self.assertIn("note: a break is under way", out)
        self.assertIn("false", self.read(SHARED))  # its own run restores it
        self.assertTrue(os.path.exists(held))
        sleeper.kill()
        sleeper.wait()
        code, out = self.call("status", "Alpha")
        self.assertIn(f"restored {SHARED}", out)

    def batch(self, *breaks):
        path = os.path.join(self.tree.name, "breaks.json")
        with open(path, "w", encoding="utf-8") as f:
            json.dump([{"in": rel, "old": old, "new": new, "what": what} for rel, old, new, what in breaks], f)
        return self.call("breaks", "Alpha", path)

    def test_a_batch_with_a_break_not_made_says_so_at_the_end_and_in_status(self):
        code, out = self.batch((CARD, "draw(you, 1)", "draw(you, 2)", "draws one"),
                               (SHARED, "no such text", "x", "filter widened"))
        self.assertEqual(code, 1)
        self.assertNotIn("every break in the file is made", out)
        self.assertLess(out.index("NOT MADE: filter widened"), out.index("caught: draws one"))  # said before any build
        tail = out.strip().splitlines()[-2:]
        self.assertEqual(tail[0], "1 of 2 breaks NOT MADE - fix each one's text in the breaks file and run the same "
                                  "command again (those made are passed over), or `drop` it:")
        self.assertIn(f"NOT MADE: filter widened - \"old\" must be in {SHARED} exactly once; it is there 0 times", tail[1])
        self.assertEqual(len(self.played), 1)
        status = self.call("status", "Alpha")[1]
        self.assertIn("breaks NOT MADE: 1", status)
        self.assertIn(f"NOT MADE  filter widened  [{SHARED}: 'no such text' -> 'x']", status)
        # Its text put right under the same description, the batch makes it and passes over the one made.
        code, out = self.batch((CARD, "draw(you, 1)", "draw(you, 2)", "draws one"),
                               (SHARED, "true", "false", "filter widened"))
        self.assertEqual(code, 0, out)
        self.assertEqual(out.strip().splitlines()[-1], "every break in the file is made")
        self.assertEqual(len(self.played), 2)
        self.assertNotIn("NOT MADE", self.call("status", "Alpha")[1])

    def test_a_break_that_does_not_build_is_not_made(self):
        card_check.play_few = lambda card: (None, "error[E0308]: mismatched types")
        code, out = self.batch((CARD, "draw(you, 1)", "draw(you, \"1\")", "draws one"))
        self.assertEqual(code, 1)
        self.assertIn("1 of 1 breaks NOT MADE", out)
        self.assertIn("NOT MADE  draws one", self.call("status", "Alpha")[1])
        self.assertEqual(self.call("drop", "Alpha", "--break", "draws one", "--why", "made another way")[0], 0)
        status = self.call("status", "Alpha")[1]
        self.assertNotIn("NOT MADE", status)
        self.assertIn("dropped break: draws one - made another way", status)

    def test_rebreak_names_a_break_whose_text_is_gone(self):
        self.batch((CARD, "draw(you, 1)", "draw(you, 2)", "draws one"), (SHARED, "true", "false", "filter widened"))
        with open(os.path.join(self.tree.name, CARD), "w", encoding="utf-8", newline="\n") as f:
            f.write("fn resolve(g: &mut Game) { g.draw(you, 3); }\n")
        code, out = self.call("rebreak", "Alpha")
        self.assertEqual(code, 1)
        self.assertIn("1 of 2 DIRTY breaks DROPPED", out)
        self.assertEqual(out.strip().splitlines()[-1], "  DROPPED: draws one")
        self.assertNotIn("every DIRTY break", out)
        self.assertIn("dropped break: draws one - its text 'draw(you, 1)' is no longer in", self.call("status", "Alpha")[1])

    def test_a_break_made_does_not_clear_another_of_its_description_the_batch_did_not_make(self):
        code, out = self.batch((SHARED, "no such text", "x", "filter widened"), (SHARED, "true", "false", "filter widened"))
        self.assertEqual(code, 1, out)
        self.assertNotIn("every break in the file is made", out)
        self.assertIn("1 of 2 breaks NOT MADE", out)
        self.assertIn("NOT MADE  filter widened", self.call("status", "Alpha")[1])

    def test_the_verdict_is_the_batchs_own_whatever_another_call_writes_to_the_ledger(self):
        def play_while_another_call_writes(card):  # a writer that knows nothing of the NOT MADE, as a stale copy
            ledger = card_check.load("Alpha")
            ledger["not_made"] = []
            with card_check.changing("Alpha") as current:
                current.clear()
                current.update(ledger)
            return CAUGHT
        card_check.play_few = play_while_another_call_writes
        code, out = self.batch((SHARED, "no such text", "x", "gains no life"), (SHARED, "true", "false", "filter widened"))
        self.assertEqual(code, 1, out)
        self.assertIn("1 of 2 breaks NOT MADE", out)
        self.assertIn("NOT MADE: gains no life", out.strip().splitlines()[-1])

    def test_ledger_changes_made_at_once_are_none_of_them_lost(self):
        import threading
        def write(n):
            for i in range(15):
                with card_check.changing("Alpha") as ledger:
                    ledger["notes"].append({"text": f"{n}-{i}", "at": "", "inputs": {}})
        threads = [threading.Thread(target=write, args=(n,)) for n in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(len(card_check.load("Alpha")["notes"]), 60)
        self.assertIsNone(card_check.holder_of(card_check.ledger_path("Alpha") + ".lock"))

    def test_drop_singles_out_one_of_two_breaks_with_one_description(self):
        what = "a spell gone from the stack has no mana value"
        card_check.play_few = lambda card: ((4, 0, [], "4 pass, 0 fail"), "")  # the first, written wrong, SURVIVED
        self.batch((SHARED, "true", "true || false", what))
        card_check.play_few = self.play  # remade right, under the same description, and caught
        self.batch((SHARED, "true", "false", what))
        status = self.call("status", "Alpha")[1]
        lines = [l for l in status.splitlines() if what in l]
        self.assertEqual(len(lines), 2)
        ids = [l.rsplit("--break ", 1)[1].rstrip(")") for l in lines]
        self.assertNotEqual(ids[0], ids[1])
        self.assertTrue(lines[0].lstrip().startswith("SURVIVED"))
        code, out = self.call("drop", "Alpha", "--break", what, "--why", "written wrong")
        self.assertEqual(code, 2)
        self.assertIn("2 breaks match", out)
        self.assertIn(f"--break {ids[0]}", out)
        self.assertIn(f"--break {ids[1]}", out)
        code, out = self.call("drop", "Alpha", "--break", ids[0], "--why", "written wrong; remade and caught")
        self.assertEqual(code, 0, out)
        breaks = card_check.load("Alpha")["breaks"]
        self.assertEqual([(b["new"], b["result"]) for b in breaks], [("false", "caught")])
        status = self.call("status", "Alpha")[1]
        self.assertNotIn("--break", status)  # one left of that description: its words name it
        self.assertIn(f"dropped break: {what} - written wrong; remade and caught", status)

    def test_a_dirty_break_and_the_not_made_of_its_text_have_their_own_ids(self):
        breaks = ((CARD, "draw(you, 1)", "draw(you, 2)", "draws one"),)
        self.assertEqual(self.batch(*breaks)[0], 0)
        with open(os.path.join(self.tree.name, CARD), "w", encoding="utf-8", newline="\n") as f:
            f.write("fn resolve(g: &mut Game) { g.draw(you, 3); }\n")
        self.assertEqual(self.batch(*breaks)[0], 1)  # its text is gone: the same file run again records it NOT MADE
        lines = [l for l in self.call("status", "Alpha")[1].splitlines() if "draws one" in l]
        self.assertEqual([l.split()[0] for l in lines], ["DIRTY", "NOT"])
        ids = [l.rsplit("--break ", 1)[1].rstrip(")") for l in lines]
        self.assertNotEqual(ids[0], ids[1])
        self.assertEqual(self.call("drop", "Alpha", "--break", ids[0], "--why", "its code is gone")[0], 0)
        ledger = card_check.load("Alpha")
        self.assertEqual((len(ledger["breaks"]), len(ledger["not_made"])), (0, 1))
        self.assertEqual(self.call("drop", "Alpha", "--break", ids[1], "--why", "its code is gone")[0], 0)
        self.assertEqual(card_check.load("Alpha")["not_made"], [])

    def test_wait_does_not_wait_on_the_marker_of_a_killed_run(self):
        marker = card_check.ledger_path("Alpha") + ".breaking"
        os.makedirs(os.path.dirname(marker), exist_ok=True)
        card_check.hold_marker(marker)
        self.assertTrue(card_check.marker_live(marker))
        with open(marker, "w", encoding="utf-8") as f:
            f.write(f"{self.dead_pid()} ")
        self.assertFalse(card_check.marker_live(marker))
        code, out = self.call("wait", "Alpha", "breaks", "--max", "5")
        self.assertEqual(code, 0, out)

    @unittest.skipUnless(os.name == "nt", "pid 4 is Windows's System process")
    def test_a_killed_runs_id_given_to_a_process_this_user_cannot_open_is_a_killed_run(self):
        self.assertFalse(card_check.running(4))
        self.left_by_a_killed_run(4)
        marker = card_check.ledger_path("Alpha") + ".breaking"
        with open(marker, "w", encoding="utf-8") as f:
            f.write("4 ")
        self.assertFalse(card_check.marker_live(marker))
        code, out = self.call("note", "Alpha", "read it")
        self.assertEqual(code, 0, out)
        self.assertIn(f"restored {SHARED}", out)
        self.assertEqual(self.read(SHARED), "pub fn any_creature() -> bool { true }\n")

    def held_by(self, command="breaks"):
        """The worktree held by another process, as a batch of breaks holds it from first to last: that process."""
        return hold_in_child(self, card_check.worktree_lock(), "Beta", command)

    def test_a_run_holding_the_worktree_refuses_a_second_one_and_names_the_way_out(self):
        holder = self.held_by()
        for argv in (("break", "Alpha", "--in", SHARED, "--old", "true", "--new", "false", "--what", "w"),
                     ("breaks", "Alpha", "x.json"), ("run", "Alpha", "lint"), ("note", "Alpha", "read it")):
            code, out = self.call(*argv)
            self.assertEqual(code, 5, argv)
            self.assertIn(f"`breaks` for Beta (pid {holder.pid}", out)
            self.assertIn("`card-check.py wait \"Beta\" breaks`", out)
            self.assertIn(f"`taskkill /F /PID {holder.pid}`", out)
        self.assertEqual(self.played, [])
        self.assertEqual(self.call("status", "Alpha")[0], 0)  # reading the ledger takes no hold
        # A tool the holding call starts runs inside its hold.
        os.environ[card_check.HOLDER] = str(holder.pid)
        try:
            card_check.take_worktree("Beta", "run")()
        finally:
            os.environ.pop(card_check.HOLDER, None)
        # A run still going is never freed by `restore --stopped`, its own break included ...
        held = self.left_by_a_killed_run(holder.pid)
        with open(held, encoding="utf-8") as f:
            record = json.load(f)
        record["started"] = card_check.process_started(holder.pid)
        with open(held, "w", encoding="utf-8") as f:
            json.dump(record, f)
        code, out = self.call("restore", "--stopped", str(holder.pid))
        self.assertEqual(code, 5, out)
        self.assertIn(f"taskkill /F /PID {holder.pid}", out)
        self.assertIn("false", self.read(SHARED))
        # ... and once it has ended - killed, the OS frees its hold - the next call puts back what it left.
        holder.kill()
        holder.wait()
        code, out = self.break_shared()
        self.assertEqual(code, 0, out)
        self.assertIn(f"restored {SHARED}", out)

    def test_stopped_frees_a_pid_whose_start_time_is_unknown_once_it_is_no_run(self):
        self.left_by_a_killed_run(self.dead_pid())  # its start time unknown (`started` None)
        code, out = self.call("restore", "--stopped", "999999")
        self.assertEqual(code, 0, out)
        self.assertIn(f"restored {SHARED}", out)

    def test_the_worktree_is_held_for_a_call_and_freed_after_it_and_after_a_killed_one(self):
        seen = []
        card_check.play_few = lambda card: (seen.append(card_check.holder_of(card_check.worktree_lock())), CAUGHT)[1]
        self.assertEqual(self.break_shared()[0], 0)
        self.assertEqual(seen[0]["pid"], os.getpid())
        self.assertEqual(seen[0]["command"], "break")
        self.assertIsNone(card_check.holder_of(card_check.worktree_lock()))
        holder = self.held_by()
        holder.kill()
        holder.wait()
        self.assertEqual(self.call("note", "Alpha", "read it")[0], 0)

    def test_of_several_calls_starting_at_once_beside_a_dead_holder_exactly_one_gets_the_hold(self):
        holder = self.held_by()
        holder.kill()
        holder.wait()
        lock = card_check.worktree_lock()
        racers = [subprocess.Popen([sys.executable, "-c", RACE_CHILD, os.path.join(HERE, "card-check.py"), lock],
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) for _ in range(6)]
        results = [r.communicate(timeout=120) for r in racers]
        self.assertEqual([e for _, e in results if e.strip()], [])  # no traceback
        self.assertEqual(sorted(o.strip() for o, _ in results), ["busy"] * 5 + ["held"])

    def test_ledger_changes_from_several_processes_beside_a_dead_holder_are_all_kept(self):
        holder = hold_in_child(self, card_check.ledger_path("Alpha") + ".lock", "Alpha", "note")
        holder.kill()
        holder.wait()
        writers = [subprocess.Popen([sys.executable, "-c", NOTE_CHILD, os.path.join(HERE, "card-check.py"),
                                     self.tree.name, str(n), "5"], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                    text=True) for n in range(6)]
        results = [w.communicate(timeout=300) for w in writers]
        self.assertEqual([e for _, e in results if e.strip()], [])  # no traceback
        self.assertEqual(len(card_check.load("Alpha")["notes"]), 30)

    def test_a_try_failed_by_another_calls_look_or_a_holder_letting_go_is_tried_again(self):
        lock, real_try, real_holder = card_check.worktree_lock(), card_check.try_lock, card_check.holder_of
        self.addCleanup(setattr, card_check, "try_lock", real_try)
        self.addCleanup(setattr, card_check, "holder_of", real_holder)
        tries = []

        def looked_at(path):  # the first try meets another call's `holder_of`, which has the lock for that instant
            tries.append(path)
            if len(tries) == 1:
                card_check.unlock(real_try(path))
                return None
            return real_try(path)
        card_check.try_lock = looked_at
        card_check.take_worktree("Alpha", "breaks")()
        self.assertEqual(card_check.holder_of(lock), None)
        card_check.try_lock = real_try
        holder = self.held_by()

        def let_go(path):  # the holder ends between this call's try and its look at who holds it
            holder.kill()
            holder.wait()
            return real_holder(path)
        card_check.holder_of = let_go
        release = card_check.take_worktree("Alpha", "breaks")
        card_check.holder_of = real_holder
        self.assertEqual(card_check.holder_of(lock)["pid"], os.getpid())
        release()
        # A live holder is still named and refused: only `try_lock` grants the hold.
        holder = self.held_by()
        with self.assertRaises(card_check.Busy) as busy:
            card_check.take_worktree("Alpha", "breaks")
        self.assertEqual(busy.exception.args[0]["pid"], holder.pid)

    def test_a_ledger_held_a_minute_is_refused_naming_the_call_that_holds_it(self):
        saved = card_check.LEDGER_WAIT
        self.addCleanup(setattr, card_check, "LEDGER_WAIT", saved)
        card_check.LEDGER_WAIT = 0.2
        holder = subprocess.Popen([sys.executable, "-c", LEDGER_HOLD_CHILD, os.path.join(HERE, "card-check.py"),
                                   self.tree.name], stdout=subprocess.PIPE, text=True)
        self.addCleanup(holder.wait)
        self.addCleanup(holder.kill)
        self.assertEqual(holder.stdout.readline().strip(), "held")
        with self.assertRaises(SystemExit) as stopped:
            with card_check.changing("Alpha"):
                pass
        said = str(stopped.exception.code)
        self.assertIn(f"`card-check.py note` (pid {holder.pid}, since ", said)
        self.assertIn(f"`taskkill /F /PID {holder.pid}`", said)
        holder.kill()
        holder.wait()
        with card_check.changing("Alpha") as ledger:  # its details are the next holder's to write over
            ledger["notes"].append({"text": "after", "at": "", "inputs": {}})
        self.assertEqual([n["text"] for n in card_check.load("Alpha")["notes"]], ["held", "after"])

    def test_scratch_files_of_killed_writers_are_cleared_and_live_ones_kept(self):
        sleeper = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
        self.addCleanup(sleeper.wait)
        self.addCleanup(sleeper.kill)
        folder = os.path.dirname(card_check.ledger_path("Alpha"))
        running = os.path.dirname(card_check.worktree_lock())
        dead = self.dead_pid()
        names = {os.path.join(folder, f"alpha.json.{dead}-12.tmp"): False,
                 os.path.join(running, f"x.lock.holder.{dead}-3.tmp"): False,
                 os.path.join(folder, f"alpha.json.{os.getpid()}-12.tmp"): True,
                 os.path.join(running, f"x.lock.holder.{sleeper.pid}-3.tmp"): True,
                 os.path.join(folder, "beta.json"): True, os.path.join(folder, "beta.json.tmp"): True}
        for name in names:
            os.makedirs(os.path.dirname(name), exist_ok=True)
            with open(name, "w", encoding="utf-8") as f:
                f.write("{}")
        self.assertEqual(self.call("status", "Alpha")[0], 0)
        self.assertEqual({n: os.path.exists(n) for n in names}, names)

    def test_run_mutate_puts_back_at_once_a_mutant_its_killed_child_left(self):
        path = os.path.join(self.tree.name, CARD)

        def killed_child(command):  # card-mutate, killed with a mutant in the card's file
            with open(path, "rb") as f:
                original = f.read()
            mutant = original.replace(b"1", b"2")
            held = card_check.hold_original("Alpha", path, f"card-mutate's change {CARD}:1 1 to 2", original, mutant)
            with open(held, encoding="utf-8") as f:
                record = json.load(f)
            record["pid"], record["started"] = self.dead_pid(), None
            with open(held, "w", encoding="utf-8") as f:
                json.dump(record, f)
            with open(path, "wb") as f:
                f.write(mutant)
            return 1, "[1/3] crates/cantrip-cards/src/cards/alpha.rs:1 1 to 2: "
        saved = card_check.run_tool
        self.addCleanup(setattr, card_check, "run_tool", saved)
        card_check.run_tool = killed_child
        code, out = self.call("run", "Alpha", "mutate")
        self.assertEqual(code, 1)
        self.assertIn(f"restored {CARD}: the break \"card-mutate's change", out)
        self.assertEqual(self.read(CARD), "fn resolve(g: &mut Game) { g.draw(you, 1); }\n")
        self.assertEqual(self.held(), [])

    def test_a_file_edited_while_its_break_is_played_is_not_written_over(self):
        def edit_then_play(card):
            with open(os.path.join(self.tree.name, SHARED), "a", encoding="utf-8") as f:
                f.write("// an edit made meanwhile\n")
            return CAUGHT
        card_check.play_few = edit_then_play
        code, out = self.break_shared()
        self.assertEqual(code, 4)
        self.assertIn("BREAK VOID", out)
        self.assertIn("// an edit made meanwhile", self.read(SHARED))
        self.assertEqual(card_check.load("Alpha")["breaks"], [])
        code, out = self.call("status", "Alpha")
        self.assertEqual(code, 4)  # until it is put right by hand
        self.assertEqual(self.call("restore", "--keep", SHARED)[0], 0)

    def test_a_file_put_back_while_its_break_is_played_records_nothing(self):
        def put_back_then_play(card):
            with open(os.path.join(self.tree.name, SHARED), "w", encoding="utf-8", newline="\n") as f:
                f.write("pub fn any_creature() -> bool { true }\n")
            return ((4, 0, [], "4 pass, 0 fail"), "")
        card_check.play_few = put_back_then_play
        code, out = self.break_shared()
        self.assertEqual(code, 1)
        self.assertIn("NOT MADE: filter widened", out)
        self.assertEqual(card_check.load("Alpha")["breaks"], [])
        self.assertEqual(self.held(), [])


# A process that takes a lock, says so, and keeps it until it is killed.
HOLD_CHILD = """
import importlib.util, sys, time
spec = importlib.util.spec_from_file_location("cc", sys.argv[1])
cc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cc)
fd = cc.try_lock(sys.argv[2])
assert fd is not None
cc.write_holder(sys.argv[2], sys.argv[3], sys.argv[4])
print("held", flush=True)
time.sleep(120)
"""

# A call that tries for the worktree's hold, says whether it got it, and keeps it a moment so the others try meanwhile.
RACE_CHILD = """
import importlib.util, sys, time
spec = importlib.util.spec_from_file_location("cc", sys.argv[1])
cc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cc)
cc.worktree_lock = lambda: sys.argv[2]
try:
    release = cc.take_worktree("Alpha", "breaks")
except cc.Busy:
    print("busy")
else:
    print("held", flush=True)
    time.sleep(3)
    release()
"""

# A call that writes notes to a scratch tree's ledger through `changing`, one at a time.
NOTE_CHILD = """
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location("cc", sys.argv[1])
cc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cc)
cc.ROOT, cc.COMMON = sys.argv[2], os.path.join(sys.argv[2], ".git")
for i in range(int(sys.argv[4])):
    with cc.changing("Alpha") as ledger:
        ledger["notes"].append({"text": sys.argv[3] + "-" + str(i), "at": "", "inputs": {}})
"""


# A `note` call that writes a note to a scratch tree's ledger, then has the ledger again and keeps it until killed.
LEDGER_HOLD_CHILD = """
import importlib.util, os, sys, time
spec = importlib.util.spec_from_file_location("cc", sys.argv[1])
cc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cc)
cc.ROOT, cc.COMMON = sys.argv[2], os.path.join(sys.argv[2], ".git")
cc.CALL["command"] = "note"
with cc.changing("Alpha") as ledger:
    ledger["notes"].append({"text": "held", "at": "", "inputs": {}})
with cc.changing("Alpha") as ledger:
    print("held", flush=True)
    time.sleep(120)
"""


def hold_in_child(test, lock, card, command):
    """Another process holding `lock`, as a call holds it: killed at the test's end, if not before."""
    child = subprocess.Popen([sys.executable, "-c", HOLD_CHILD, os.path.join(HERE, "card-check.py"), lock, card, command],
                             stdout=subprocess.PIPE, text=True)
    test.addCleanup(child.wait)
    test.addCleanup(child.kill)
    test.assertEqual(child.stdout.readline().strip(), "held")
    return child


if __name__ == "__main__":
    unittest.main()
