use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[
        ability(cost("{4}"), effects::plus_one_counter_on_this, "{4}: Put a +1/+1 counter on this creature."),
        triggered(THIS_DIES, effects::draw_for_each_counter_on_this::<{ CounterKind::PlusOne as usize }>, "When this creature dies, draw a card for each +1/+1 counter on it."),
    ],
    ..oracle::MARKETBACK_WALKER
};
