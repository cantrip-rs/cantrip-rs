use cantrip_api::*;
use cantrip_mechanics::fight;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            fight::this_fights_first_target,
            "When this creature enters, it fights up to one target creature you don't control. (Each deals damage equal to its power to the other.)",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()]),
    ],
    ..oracle::PHERES_BAND_BRAWLER
};
