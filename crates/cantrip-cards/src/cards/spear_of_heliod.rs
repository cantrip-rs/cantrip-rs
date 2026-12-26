use cantrip_api::*;
use cantrip_mechanics::{effects, statics::CREATURES_YOU_CONTROL_GET_PLUS_ONE, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[CREATURES_YOU_CONTROL_GET_PLUS_ONE],
    abilities: &[ability(
        cost("{1}{W}{W}").and(TAP),
        effects::destroy_first_target,
        "{1}{W}{W}, {T}: Destroy target creature that dealt damage to you this turn.",
    )
    .targets(&[targets::CREATURE_THAT_DEALT_DAMAGE_TO_YOU_THIS_TURN])],
    ..oracle::SPEAR_OF_HELIOD
};
