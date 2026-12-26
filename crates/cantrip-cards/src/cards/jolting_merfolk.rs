use cantrip_api::*;
use cantrip_mechanics::{effects, fading, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<4>),
    abilities: &[
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Jolting Merfolk. If you can't, sacrifice it."),
        ability(remove_counters(CounterKind::Fade, 1), effects::tap_targets, "Remove a fade counter from this creature: Tap target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::JOLTING_MERFOLK
};
