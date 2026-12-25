use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        triggers::subject_gets_and_gains_haste::<2, 0>,
        "Whenever another creature you control enters, that creature gets +2/+0 and gains haste until end of turn.",
    )],
    ..oracle::OGRE_BATTLEDRIVER
};
