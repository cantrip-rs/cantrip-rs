use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        triggered(
            triggers::CREATURE_YOU_CONTROL_ATTACKS_ALONE,
            effects::may_tap_target,
            "Whenever a creature you control attacks alone, you may tap target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::ANGELIC_BENEDICTION
};
