"""Tests of how new-card.py drafts a face as a content file has it, from Scryfall's fields as they are printed:

    python -m unittest tools/maintenance/test_new_card.py
"""

import importlib.util
import os
import sys
import unittest
import warnings

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

def tool(name):
    """The tool of that file name, which its hyphen keeps from an ordinary import."""
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


new_card, ability_index = tool("new-card"), tool("ability-index")


def drafted(name, type_line, text, power, toughness):
    face = {"name": name, "type_line": type_line, "oracle_text": text, "power": power, "toughness": toughness}
    return new_card._face(face, [name], ability_index, new_card._core_keywords())


class Striations(unittest.TestCase):
    def setUp(self):
        warnings.simplefilter("ignore", ResourceWarning)  # the tool reads files with a bare open(...).read()

    def test_the_last_row_of_a_die_table_is_no_striation(self):
        """CR 706.3a: the creature keeps its power and toughness, and a keyword line below the table is its own."""
        face = drafted("Table Test", "Creature — Elf", "{T}: Roll a d20.\n1—19 | Draw a card.\n20+ | Draw two cards.\nVigilance", "1", "3")
        self.assertEqual((face["power"], face["toughness"]), (1, 3))
        self.assertNotIn("stationPt", face)
        self.assertEqual(face["keywords"], ["Vigilance"])

    def test_a_station_cards_box_and_band_are_not_its_own(self):
        """CR 722.2a-c: the box is kept as it is printed, and only the keywords above the first band are the card's."""
        face = drafted("Station Test", "Artifact — Spacecraft", "Trample\nStation (Tap another creature you control.)\n8+ | Flying, haste", "6", "7")
        self.assertEqual(face["stationPt"], "6/7")
        self.assertNotIn("power", face)
        self.assertNotIn("toughness", face)
        self.assertEqual(face["keywords"], ["Trample"])


class KeywordLines(unittest.TestCase):
    def setUp(self):
        warnings.simplefilter("ignore", ResourceWarning)

    def test_keywords_parted_by_a_semicolon_are_each_read(self):
        """Angel of Salvation prints "Flash; convoke" on one line: a core keyword and a flag, as if a comma parted them."""
        face = drafted("Semicolon Test", "Creature — Angel", "Flash; convoke (Your creatures can help cast this spell.)\nFlying", "5", "5")
        self.assertEqual(face["keywords"], ["Flash", "Flying"])
        self.assertTrue(face["convoke"])


if __name__ == "__main__":
    unittest.main()
