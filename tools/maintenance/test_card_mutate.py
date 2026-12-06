"""Tests of what card-mutate.py builds when it builds few cards:

    python -m unittest tools/maintenance/test_card_mutate.py
"""

import importlib.util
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


if __name__ == "__main__":
    unittest.main()
