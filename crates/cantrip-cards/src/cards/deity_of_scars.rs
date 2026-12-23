use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_minus_one_counters::<2>),
    abilities: &[ability(
        cost("{B/G}").and(remove_counters(CounterKind::MinusOne, 1)),
        regenerate::this_effect,
        "{B/G}, Remove a -1/-1 counter from this creature: Regenerate this creature.",
    )],
    ..oracle::DEITY_OF_SCARS
};
