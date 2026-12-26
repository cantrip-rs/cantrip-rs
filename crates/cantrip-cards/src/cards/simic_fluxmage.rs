use cantrip_api::*;
use cantrip_mechanics::{effects, evolve, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        ability(cost("{1}{U}").and(TAP), effects::move_a_plus_one_counter_from_this_onto_target, "{1}{U}, {T}: Move a +1/+1 counter from this creature onto target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::SIMIC_FLUXMAGE
};
