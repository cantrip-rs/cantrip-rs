use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."" (CR 111.1):
/// the token is made as the trigger resolves. Devoid is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_eldrazi_scions::<1>,
        "When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::INCUBATOR_DRONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
