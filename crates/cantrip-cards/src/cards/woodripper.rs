use cantrip_api::*;
use cantrip_mechanics::{effects, fading, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<3>),
    abilities: &[
        ability(
            cost("{1}").and(remove_counters(CounterKind::Fade, 1)),
            effects::destroy_first_target,
            "{1}, Remove a fade counter from this creature: Destroy target artifact.",
        )
        .targets(&[targets::ARTIFACT]),
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Woodripper. If you can't, sacrifice it."),
    ],
    ..oracle::WOODRIPPER
};
