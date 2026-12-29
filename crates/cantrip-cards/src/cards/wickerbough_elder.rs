use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature enters with a -1/-1 counter on it." (CR 614.1c)
    enters: Some(effects::enters_with_minus_one_counters::<1>),
    abilities: &[ability(
        cost("{G}").and(remove_counters(CounterKind::MinusOne, 1)),
        effects::destroy_first_target,
        "{G}, Remove a -1/-1 counter from this creature: Destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::WICKERBOUGH_ELDER
};
