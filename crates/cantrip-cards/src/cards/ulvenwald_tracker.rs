use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}, {T}"), fight::first_target_fights_second, "{1}{G}, {T}: Target creature you control fights another target creature.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN])],
    ..oracle::ULVENWALD_TRACKER
};
