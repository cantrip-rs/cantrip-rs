use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}"), effects::first_target_gains_flying, "{2}: Target creature gains flying until end of turn.")
            .targets(&[targets::CREATURE]),
        ability(cost("{5}").and(TAP), effects::destroy_first_target, "{5}, {T}: Destroy target creature with flying.")
            .targets(&[targets::CREATURE_WITH_FLYING]),
    ],
    ..oracle::PREDATOR_FLAGSHIP
};
