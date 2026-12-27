use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."" (CR 700.4,
/// 111.1): the trigger looks back at the creature as it died.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_eldrazi_scions::<1>,
        "When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::BLISTERPOD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
