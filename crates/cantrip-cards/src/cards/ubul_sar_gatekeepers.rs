use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets::<-2, -2>,
        "When this creature enters, if you control two or more Gates, target creature an opponent controls gets -2/-2 until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
    .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Gate) }>)],
    ..oracle::UBUL_SAR_GATEKEEPERS
};
