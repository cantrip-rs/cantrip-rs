use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_have_target_creature_get_minus::<1>,
        "When this creature enters, you may have target creature get -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FOURTH_BRIDGE_PROWLER
};
