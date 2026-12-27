use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_eldrazi_scions::<1>,
            "When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\"",
        ),
        triggered(
            triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES,
            effects::scry_one,
            "Whenever another creature you control dies, scry 1.",
        ),
    ],
    ..oracle::CATACOMB_SIFTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
