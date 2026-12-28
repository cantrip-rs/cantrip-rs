use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken creature you control dies, create a 1/1 colorless Eldrazi Scion creature token." (CR 700.4, 603.10a,
/// 111.1): the trigger looks back at the creature as it died and never at this permanent; the token is made as it resolves. Devoid
/// is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        tokens::create_eldrazi_scions::<1>,
        "Whenever another nontoken creature you control dies, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::SIFTER_OF_SKULLS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
