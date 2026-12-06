"""Tests of what card-mutate.py builds when it builds few cards:

    python -m unittest tools/maintenance/test_card_mutate.py
"""

import importlib.util
import json
import os
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
spec = importlib.util.spec_from_file_location("card_mutate", os.path.join(HERE, "card-mutate.py"))
card_mutate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(card_mutate)


class ScenarioCards(unittest.TestCase):
    def test_every_way_of_saying_a_card(self):
        text = ("# Mox Ruby in a comment\n[Bot1 Deck]\nMountain\n2 Lightning Bolt\nIsland x20\nIsland X3\n[Bot1 Sideboard]\nFury\n"
                "[Bot2 Companion]\nLurrus\n[Life]\nBot1: 7\n[Bot2 Commander]\nAtraxa\n[Basic Lands Outside]\nPlains\n"
                "[Actions]\nBot1.Hand.Fury.Cast\n[T3 Bot1.Main2]\n[Expect]\nBot1.Graveyard = Mox Pearl\n")
        self.assertEqual(card_mutate.new_card.card_scenarios.scenario_cards(text),
                         ["Mountain", "Lightning Bolt", "Island", "Island", "Fury", "Lurrus", "Atraxa", "Plains"])


class NamesReaching(unittest.TestCase):
    def test_either_face_names_both(self):
        content = card_mutate.new_card.CONTENT
        names_reaching = card_mutate.new_card.card_scenarios.names_reaching
        self.assertEqual(names_reaching("Concealing Curtains", content), ["Concealing Curtains", "Revealing Eye"])
        self.assertEqual(names_reaching("Revealing Eye", content), ["Concealing Curtains", "Revealing Eye"])
        self.assertEqual(names_reaching("Troll of Khazad-dûm", content), ["Troll of Khazad-dûm"])
        self.assertEqual(names_reaching("No Such Card Anywhere", content), ["No Such Card Anywhere"])
        # A split card by either half (CR 709.4a); an Adventure or a meld pair's back face is no card's name of its own.
        split = ["Bedeck // Bedazzle", "Bedeck", "Bedazzle"]
        self.assertEqual(names_reaching("Bedeck // Bedazzle", content), split)
        self.assertEqual(names_reaching("Bedazzle", content), split)
        self.assertEqual(names_reaching("Bonecrusher Giant", content), ["Bonecrusher Giant"])
        self.assertEqual(names_reaching("Fang, Fearless l'Cie", content), ["Fang, Fearless l'Cie"])

    def test_a_meld_card_is_made_of_its_pair(self):
        content = card_mutate.new_card.CONTENT
        made_of = card_mutate.new_card.card_scenarios.made_of
        pair = ["Fang, Fearless l'Cie", "Vanille, Cheerful l'Cie"]
        self.assertEqual(made_of("Ragnarok, Divine Deliverance", content), pair)
        self.assertEqual(made_of("ragnarok, divine deliverance", content), pair)
        for card in ("Vanille, Cheerful l'Cie", "Grapeshot", "Revealing Eye", "No Such Card Anywhere"):
            self.assertEqual(made_of(card, content), [], card)


class ScenariosUsing(unittest.TestCase):
    """The runner's rule (`corpus --card`), in a folder of scenarios git does not hold and in one it does."""

    def setUp(self):
        self.tree = tempfile.TemporaryDirectory()
        self.addCleanup(self.tree.cleanup)
        self.dir = self.tree.name
        for name, text in (("troll-of-khazad-dûm.cantrip", "[Bot1 Deck]\nTroll of Khazad-dûm\n[Bot2 Deck]\nOrnithopter\n"),
                           ("grapeshot.cantrip", "[Bot1 Deck]\n4 Grapeshot\n[Bot2 Deck]\nIsland\n"),
                           ("catapult.cantrip", "# no Grapeshot here\n[Bot1 Deck]\nGrapeshot Catapult\n[Bot2 Deck]\nIsland\n"),
                           ("eye.cantrip", "[Bot1 Deck]\nRevealing Eye\n[Bot2 Deck]\nIsland\n"),
                           ("actions.cantrip", "[Bot1 Deck]\nIsland\n[Actions]\nGrapeshot\n"),
                           ("melded.cantrip", "[Bot1 Deck]\nVanille, Cheerful l'Cie\n[Bot2 Deck]\nIsland\n"
                                              "[Bot2 Sideboard]\n2 Fang, Fearless l'Cie\n"),
                           ("vanille.cantrip", "# Fang, Fearless l'Cie is not dealt\n[Bot1 Deck]\nVanille, Cheerful l'Cie\n")):
            with open(os.path.join(self.dir, name), "w", encoding="utf-8") as f:
                f.write(text)

    def using(self, card):
        new_card = card_mutate.new_card
        return [os.path.basename(p) for p in new_card.card_scenarios.scenarios_using(card, self.dir, new_card.CONTENT)]

    def check(self):
        self.assertEqual(self.using("Grapeshot"), ["grapeshot.cantrip"])
        self.assertEqual(self.using("Grapeshot Catapult"), ["catapult.cantrip"])
        self.assertEqual(self.using("Ornithopter"), ["troll-of-khazad-dûm.cantrip"])
        self.assertEqual(self.using("Concealing Curtains"), ["eye.cantrip"])
        # Asked by its back face's name, a double-faced card is the same card (the runner resolves it to the front).
        self.assertEqual(self.using("Revealing Eye"), ["eye.cantrip"])
        self.assertEqual(self.using("revealing eye"), ["eye.cantrip"])
        # A meld card is never dealt: its scenarios deal both cards of its pair.
        self.assertEqual(self.using("Ragnarok, Divine Deliverance"), ["melded.cantrip"])
        self.assertEqual(self.using("Vanille, Cheerful l'Cie"), ["melded.cantrip", "vanille.cantrip"])

    def test_without_git(self):
        self.check()

    def test_with_no_git_on_the_path(self):
        import subprocess
        real = subprocess.run

        def no_git(command, *args, **kwargs):
            if command[0] == "git":
                raise FileNotFoundError(2, "The system cannot find the file specified", "git")
            return real(command, *args, **kwargs)
        subprocess.run = no_git
        self.addCleanup(setattr, subprocess, "run", real)
        self.check()

    def test_with_git(self):
        import subprocess
        subprocess.run(["git", "init", "-q"], cwd=self.dir, check=True)
        self.check()


class Played(unittest.TestCase):
    def setUp(self):
        self.tree = tempfile.TemporaryDirectory()
        self.addCleanup(self.tree.cleanup)
        root = self.tree.name
        cards = os.path.join(root, "cards")
        scenarios = os.path.join(root, "scenarios")
        os.mkdir(cards)
        os.mkdir(scenarios)
        for stem, text in (("alpha", "prepare: Some(&crate::beta::CARD)"), ("beta", "use super::*;"), ("gamma", ""), ("filler", ""),
                           ("zeta", "pub static EXTRA: &[&CardDef] = &[&EMBLEM];\n"),
                           ("kappa", "pub static EXTRA: &[&CardDef] = &[\n    &tokens::MAP,\n    &LOCAL,\n];\n"),
                           ("sigma", "use cantrip_mechanics::tokens::SERVO;\npub static EXTRA: &[&CardDef] = &[&SERVO];\n"),
                           ("tau", "use cantrip_mechanics::tokens::{RAT_CANT_BLOCK as RAT, MONK};\npub static EXTRA: &[&CardDef] = &[&RAT];\n"),
                           ("omega", "pub static EXTRA: &[&CardDef] = &[&tokens::MAP];\n")):
            with open(os.path.join(cards, stem + ".rs"), "w", encoding="utf-8") as f:
                f.write(text)
        for name, text in (("a", "[Bot1 Deck]\nAlpha\nFiller x3\n[Bot2 Deck]\n2 Island\n[Actions]\nGamma\n"), ("b", "[Bot1 Deck]\nGamma\n[Actions]\n")):
            with open(os.path.join(scenarios, name + ".cantrip"), "w", encoding="utf-8") as f:
                f.write(text)
        self.saved = card_mutate.new_card.SCRIPTS, card_mutate.new_card.CARDS
        self.addCleanup(self.restore)
        card_mutate.new_card.SCRIPTS, card_mutate.new_card.CARDS = scenarios, cards

    def restore(self):
        card_mutate.new_card.SCRIPTS, card_mutate.new_card.CARDS = self.saved

    def test_the_cards_played_and_the_files_they_name(self):
        self.assertEqual(card_mutate.played("Alpha"), {"alpha", "beta", "filler", "kappa", "sigma", "tau"})

    def test_a_card_only_named_in_the_actions_is_not_played(self):
        self.assertNotIn("gamma", card_mutate.played("Alpha"))

    def test_a_card_in_no_deck_is_only_itself(self):
        self.assertEqual(card_mutate.played("Beta"), {"beta", "kappa", "sigma", "tau"})

    def test_one_file_brings_each_shared_definition(self):
        self.assertEqual(card_mutate.shared_definitions(), {"kappa", "sigma", "tau"})

    def test_imports_and_aliases(self):
        self.assertEqual(card_mutate.imports("use a::b::SERVO;\nuse a::{C as D, E};\n"), {"SERVO": "a::b::SERVO", "D": "a::C", "E": "a::E"})


CARD_TEXT = "fn resolve(g: &mut Game) {\n    g.draw(you, 1);\n}\n"


class Mutants(unittest.TestCase):
    """card-mutate's mutants made on a scratch tree, the scenarios played by a fake and nothing built: each is held,
    written and put back as card-check makes a break."""

    def setUp(self):
        import subprocess
        import warnings
        warnings.simplefilter("ignore", ResourceWarning)
        self.tree = tempfile.TemporaryDirectory()
        self.addCleanup(self.tree.cleanup)
        root = self.tree.name
        self.cards = os.path.join(root, "crates", "cantrip-cards", "src", "cards")
        os.makedirs(self.cards)
        self.path = os.path.join(self.cards, "alpha.rs")
        with open(self.path, "w", encoding="utf-8", newline="\n") as f:
            f.write(CARD_TEXT)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        self.check = check = card_mutate.card_check()
        saved = ({n: getattr(check, n) for n in ("ROOT", "COMMON", "RESTORE_WAIT", "_put")},
                 {n: getattr(card_mutate, n) for n in ("ROOT", "run_scenarios", "name_few_cards", "subprocess")},
                 card_mutate.new_card.CARDS, sys.argv)
        self.addCleanup(self.put_back, saved)
        check.ROOT, check.COMMON, check.RESTORE_WAIT = root, os.path.join(root, ".git"), 0
        card_mutate.ROOT, card_mutate.new_card.CARDS = root, self.cards
        card_mutate.name_few_cards = lambda card: None
        card_mutate.subprocess = FakeSubprocess()
        card_mutate.run_scenarios = self.play
        sys.argv = ["card-mutate.py", "Alpha"]
        self.played, self.during = [], None

    def put_back(self, saved):
        checks, mutates, cards, argv = saved
        for n, v in checks.items():
            setattr(self.check, n, v)
        for n, v in mutates.items():
            setattr(card_mutate, n, v)
        card_mutate.new_card.CARDS, sys.argv = cards, argv

    def text(self):
        with open(self.path, encoding="utf-8") as f:
            return f.read()

    def play(self, card, few=False):
        text = self.text()
        if text == CARD_TEXT:
            return "survived", "1 pass, 0 fail, 0 need cards"
        self.played.append(text)
        if self.during:
            self.during(len(self.played))
        return "caught", ""

    def run_main(self):
        import contextlib
        import io
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            try:
                code = card_mutate.main()
            except SystemExit as e:
                code = e.code
        return code, out.getvalue()

    def test_each_mutant_is_held_while_played_and_put_back(self):
        seen = []

        def look(n):
            [(record, held)] = self.check.held_breaks()
            with open(self.path, "rb") as f:
                now = f.read()
            with open(held[:-5] + ".original", "rb") as f:
                kept = f.read()
            lock = self.check.holder_of(self.check.worktree_lock())
            seen.append((record["pid"], record["broken"] == self.check.digest([now]), kept, lock["command"]))
        self.during = look
        code, out = self.run_main()
        self.assertEqual(code, 0, out)
        self.assertEqual(len(self.played), 3)
        self.assertEqual(seen, [(os.getpid(), True, CARD_TEXT.encode(), "mutate")] * 3)
        self.assertEqual(self.text(), CARD_TEXT)
        self.assertEqual(self.check.held_breaks(), [])
        self.assertIsNone(self.check.holder_of(self.check.worktree_lock()))
        self.assertIn("3 caught, 0 survived", out)

    def test_a_mutant_a_killed_run_left_is_put_back_by_the_next_card_check_call(self):
        def killed(n):  # what a kill leaves: the mutant on disk and its held record, the run gone
            if n == 1:
                [(record, held)] = self.check.held_breaks()
                with open(held, encoding="utf-8") as f:
                    self.left = json.load(f), held, self.text()
        self.during = killed
        self.assertEqual(self.run_main()[0], 0)
        record, held, mutant = self.left
        record["pid"], record["started"] = 999999999, None
        with open(held, "w", encoding="utf-8") as f:
            json.dump(record, f)
        with open(held[:-5] + ".original", "wb") as f:
            f.write(CARD_TEXT.encode())
        with open(self.path, "w", encoding="utf-8", newline="\n") as f:
            f.write(mutant)
        import contextlib
        import io
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = self.check.main(["restore"])
        self.assertEqual(code, 0, out.getvalue())
        self.assertIn("restored crates/cantrip-cards/src/cards/alpha.rs: the break \"card-mutate's change", out.getvalue())
        self.assertEqual(self.text(), CARD_TEXT)

    def test_a_restore_that_fails_once_is_tried_again(self):
        real, calls = self.check._put, []

        def put(path, data):
            calls.append(data)
            if len(calls) == 2:
                raise OSError(22, "Invalid argument")
            real(path, data)
        self.check._put = put
        code, out = self.run_main()
        self.assertEqual(code, 0, out)
        self.assertEqual(self.text(), CARD_TEXT)
        self.assertEqual(self.check.held_breaks(), [])

    def test_a_file_edited_while_a_mutant_is_played_is_left_as_it_is_and_the_run_stops(self):
        def edit(n):
            with open(self.path, "a", encoding="utf-8") as f:
                f.write("// an edit made meanwhile\n")
        self.during = edit
        code, out = self.run_main()
        self.assertEqual(code, 4)
        self.assertIn("BREAK VOID", out)
        self.assertNotIn("caught,", out)  # no tally: card-check's `run mutate` reads it as NOT OK
        self.assertEqual(len(self.played), 1)
        self.assertIn("// an edit made meanwhile", self.text())
        self.assertEqual(len(self.check.held_breaks()), 1)  # card-check refuses until `restore --keep`
        self.assertIsNone(self.check.holder_of(self.check.worktree_lock()))

    def test_a_worktree_another_run_holds_is_refused_unless_that_run_started_this_one(self):
        import subprocess
        sleeper = subprocess.Popen([sys.executable, "-c", HOLD_CHILD, os.path.join(HERE, "card-check.py"),
                                    self.check.worktree_lock()], stdout=subprocess.PIPE, text=True)
        self.addCleanup(sleeper.wait)
        self.addCleanup(sleeper.kill)
        self.assertEqual(sleeper.stdout.readline().strip(), "held")
        code, out = self.run_main()
        self.assertEqual(code, 5)
        self.assertIn(f"taskkill /F /PID {sleeper.pid}", out)
        self.assertEqual(self.played, [])
        os.environ[self.check.HOLDER] = str(sleeper.pid)  # card-check's `run mutate` started this one
        try:
            self.assertEqual(self.run_main()[0], 0)
        finally:
            os.environ.pop(self.check.HOLDER, None)
        self.assertEqual(len(self.played), 3)


# Another call holding the worktree: it takes the lock, says so, and keeps it until it is killed.
HOLD_CHILD = """
import importlib.util, sys, time
spec = importlib.util.spec_from_file_location("cc", sys.argv[1])
cc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cc)
assert cc.try_lock(sys.argv[2]) is not None
cc.write_holder(sys.argv[2], "Beta", "breaks")
print("held", flush=True)
time.sleep(120)
"""


class FakeSubprocess:
    """`git diff` and the closing `cargo build`, neither run."""

    class Done:
        returncode = 0

    def run(self, *args, **kwargs):
        return self.Done()


if __name__ == "__main__":
    unittest.main()
