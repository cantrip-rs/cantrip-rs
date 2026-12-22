use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_minus_one_counters::<2>),
    abilities: &[ability(
        cost("{U}, {Q}"),
        counters::move_a_counter_from_first_target_onto_second,
        "{U}, {Q}: Move a counter from target creature onto a second target creature.",
    )
    .targets(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN])],
    ..oracle::LEECH_BONDER
};
