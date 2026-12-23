use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, fight::may_have_this_fight_first_target, "When this creature enters, you may have it fight another target creature.")
        .targets(&[targets::OTHER_CREATURE])],
    ..oracle::ATZOCAN_ARCHER
};
