use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 4>,
        "At the beginning of your upkeep, if you control five or more lands, put four +1/+1 counters on this creature.",
    )
    .condition(cantrip_mechanics::you_control_at_least_n_lands::<5>)],
    ..oracle::SCUTE_MOB
};
