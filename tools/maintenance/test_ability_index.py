"""Tests of where ability-index.py says a keyword lives, on a scratch tree of crates (never the real one):

    python -m unittest tools/maintenance/test_ability_index.py
"""

import importlib.util
import os
import sys
import tempfile
import unittest
import warnings

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
spec = importlib.util.spec_from_file_location("ability_index", os.path.join(HERE, "ability-index.py"))
ability_index = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ability_index)

CARD_RS = """
/// What else may pay a spell's total cost besides mana: convoke (CR 702.51a) and improvise (CR 702.126a).
#[derive(Clone, Copy)]
pub struct PayWith {
    pub convoke: bool,
    pub improvise: bool,
}

/// A cost.
pub struct Cost {
    pub mana: ManaCost,
    /// Emerge (CR 702.119a): the mana comes down by the sacrificed permanent's mana value.
    pub emerge: bool,
}

/// What a card in an opening hand may do (CR 103.6a).
pub struct OpeningHandAction {
    /// The counter it enters with.
    pub counter: Option<(CounterKind, u8)>,
}

pub struct DefendingCreatures {
    pub defender: PlayerId,
}

pub struct CardDef {
    pub name: &'static str,
    /// Its printed toxic N (CR 702.164a), 0 for none.
    pub toxic: u16,
    pub pay_with: PayWith,
    pub additional_cost: Cost,
    pub opening_hand: Option<OpeningHandAction>,
    /// Rebound (CR 702.88a): exiled as it resolves, cast again next upkeep.
    pub rebound: bool,
    /// Madness (CR 702.35): the cost it may be cast for when discarded.
    pub madness: Option<ManaCost>,
    /// A split card's two halves (CR 709).
    pub split: Option<(&'static CardDef, &'static CardDef)>,
}
"""

BUILD_RS = """
const KEYWORDS: [&str; 3] = [
    "Flying", "Defender", "ReadAhead",
];
fn face_fields(card: &Card) {
    let toxic: u16 = card.get("keywords").filter_map(|w| w.strip_prefix("Toxic ")).sum();
    if toxic > 0 { fields.push(format!("    toxic: {toxic},")); }
    let flag = |k: &str| card.get(k) == Some(&Value::Bool(true));
    if flag("convoke") || flag("improvise") {
        fields.push(format!("    pay_with: PayWith {{ convoke: {}, improvise: {} }},", flag("convoke"), flag("improvise")));
    }
}
"""

VOCAB_RS = """
pub enum Keyword {
    Flying = 0,
    Defender = 1,
    ReadAhead = 2,
    SplitSecond = 3,
    Rebound = 4,
}
"""

SECTIONS = {"improvise": "702.126", "convoke": "702.51", "toxic": "702.164", "rebound": "702.88", "madness": "702.35",
            "emerge": "702.119", "counter": "701.6", "defender": "702.3", "read ahead": "702.155",
            "split second": "702.61", "flying": "702.9", "aura swap": "702.65"}


class MechanicsFor(unittest.TestCase):
    def setUp(self):
        warnings.simplefilter("ignore", ResourceWarning)  # the tool reads crate sources with a bare open(...).read()
        self.tree = tempfile.TemporaryDirectory()
        self.addCleanup(self.tree.cleanup)
        root = self.tree.name
        files = {"mechanics/lib.rs": "pub mod empower;\n", "mechanics/empower.rs": "", "api/card.rs": CARD_RS,
                 "build.rs": BUILD_RS, "vocab.rs": VOCAB_RS,
                 "cards/ephemerate.rs": "pub static CARD: CardDef = CardDef { rebound: true, ..oracle::EPHEMERATE };\n",
                 "cards/krosan_grip.rs": "    keywords: Keywords::of(&[Keyword::SplitSecond]),\n",
                 "cards/plain.rs": "    rebound: false,\n"}
        for rel, text in files.items():
            os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
            with open(os.path.join(root, rel), "w", encoding="utf-8", newline="\n") as f:
                f.write(text)
        names = ("MECHANICS", "API", "ORACLE_BUILD", "VOCAB", "CARDS")
        saved = {n: getattr(ability_index, n) for n in names}
        saved_section = ability_index.cr.section
        self.addCleanup(self.restore, saved, saved_section)
        for n, rel in zip(names, ("mechanics", "api", "build.rs", "vocab.rs", "cards")):
            setattr(ability_index, n, os.path.join(root, rel))
        ability_index.cr.section = lambda name: ((SECTIONS[name.lower()], name) if name.lower() in SECTIONS else None)
        self.clear()

    def clear(self):
        for cache in (ability_index._sources, ability_index._built, ability_index._fields):
            cache.clear()
        ability_index._card_sources.clear()

    def restore(self, saved, saved_section):
        for n, v in saved.items():
            setattr(ability_index, n, v)
        ability_index.cr.section = saved_section
        self.clear()

    def test_a_content_json_flag_is_named_as_the_flag_the_oracle_build_reads(self):
        said = ability_index.mechanics_for("improvise")
        self.assertTrue(said.startswith('"improvise": true in the content JSON'), said)
        self.assertIn("`pay_with: PayWith { improvise }`", said)
        self.assertNotIn("Rust file", said)
        self.assertIn('"convoke": true', ability_index.mechanics_for("convoke"))

    def test_a_field_the_oracle_build_writes_from_the_content_keywords(self):
        said = ability_index.mechanics_for("toxic")
        self.assertTrue(said.startswith('"Toxic N" in the content JSON\'s keywords'), said)
        self.assertNotIn("Rust file", said)

    def test_a_field_set_in_rust_names_its_value_and_a_card_that_sets_it(self):
        said = ability_index.mechanics_for("rebound")
        self.assertIn("`rebound: true`, as ephemerate.rs does", said)
        self.assertIn("set in the card's Rust file", said)
        said = ability_index.mechanics_for("madness")
        self.assertIn("`madness: Some(..)`; no implemented card sets it yet", said)

    def test_a_field_of_a_struct_used_in_several_places_is_named_by_the_struct(self):
        self.assertIn("the `Cost { emerge }` field", ability_index.mechanics_for("emerge"))

    def test_a_core_keyword_is_named_by_where_the_card_lists_it(self):
        said = ability_index.mechanics_for("read ahead")
        self.assertEqual(said, 'core keyword Keyword::ReadAhead ("ReadAhead" in the content JSON\'s keywords, which the '
                               'oracle build reads; no code)')
        said = ability_index.mechanics_for("split second")
        self.assertIn("the oracle build does not read from the content JSON", said)
        self.assertIn("as krosan_grip.rs does", said)
        self.assertNotIn("`split`", said)

    def test_a_field_about_something_else_is_never_the_keywords_home(self):
        self.assertIsNone(ability_index.mechanics_for("counter"))  # an opening-hand action's counter, not 701.6
        self.assertIn("Keyword::Defender", ability_index.mechanics_for("defender"))  # not an attack's defender
        self.assertIsNone(ability_index.mechanics_for("aura swap"))

    def test_a_named_keyword_falls_back_to_its_first_words_module(self):
        self.assertEqual(ability_index.mechanics_for("Empower Jace"), "cantrip_mechanics::empower")


if __name__ == "__main__":
    unittest.main()
