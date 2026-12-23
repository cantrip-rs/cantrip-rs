use cantrip_api::*;
use cantrip_mechanics::{persist, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[persist::trigger(
        "Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_with_a_counter_of_kind::<{ CounterKind::MinusOne as usize }>,
        statics::have_trample,
        "This creature has trample as long as it has a -1/-1 counter on it.",
    )],
    ..oracle::THUNDERBLUST
};
