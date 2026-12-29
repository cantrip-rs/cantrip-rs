use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(
        cost("{1}{G}").and(TAP),
        effects::plus_one_counter_on_this,
        "{1}{G}, {T}: Put a +1/+1 counter on Big Bertha.",
    )],
    ..oracle::BIG_BERTHA
};
