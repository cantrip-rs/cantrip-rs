use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Vigilance]).0 }>,
        "Visit — Put a +1/+1 counter on target creature you control. That creature gains vigilance until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::FOAM_WEAPONS_KIOSK
};
