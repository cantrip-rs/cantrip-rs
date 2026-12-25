use cantrip_api::*;
use cantrip_mechanics::{amplify, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(amplify::enters::<1>),
    abilities: &[ability(
        TAP,
        effects::this_deals_damage_for_each_counter_on_it_to_first_target::<{ CounterKind::PlusOne as usize }>,
        "{T}: This creature deals damage equal to the number of +1/+1 counters on it to target attacking or blocking creature.",
    )
    .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE])],
    ..oracle::DARU_STINGER
};
