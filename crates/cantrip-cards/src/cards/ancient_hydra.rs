use cantrip_api::*;
use cantrip_mechanics::{effects, fading, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<5>),
    abilities: &[
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Ancient Hydra. If you can't, sacrifice it."),
        ability(cost("{1}").and(remove_counters(CounterKind::Fade, 1)), effects::damage_first_target::<1>, "{1}, Remove a fade counter from this creature: It deals 1 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::ANCIENT_HYDRA
};
