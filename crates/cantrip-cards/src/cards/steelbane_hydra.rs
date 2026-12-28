use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(
        cost("{2}{G}").and(remove_counters(CounterKind::PlusOne, 1)),
        effects::destroy_first_target,
        "{2}{G}, Remove a +1/+1 counter from this creature: Destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::STEELBANE_HYDRA
};
