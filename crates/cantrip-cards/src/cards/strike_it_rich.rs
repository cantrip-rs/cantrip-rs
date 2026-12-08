use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Create a Treasure token." (CR 111.10a)
    spell: spell(&[], tokens::create_a_treasure),
    // "Flashback {2}{R}" (CR 702.34a)
    ways: &[flashback::way(cost("{2}{R}"), "Flashback {2}{R}")],
    ..oracle::STRIKE_IT_RICH
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
