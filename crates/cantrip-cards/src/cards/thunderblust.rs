use cantrip_api::*;
use cantrip_mechanics::{persist, statics};
use cantrip_oracle as oracle;

/// "As long as it has a -1/-1 counter on it" (CR 122.1, 611.3a): asked again whenever characteristics are computed.
fn itself_with_a_minus_one_counter(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).counters(CounterKind::MinusOne) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[persist::trigger(
        "Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_a_minus_one_counter,
        statics::have_trample,
        "This creature has trample as long as it has a -1/-1 counter on it.",
    )],
    ..oracle::THUNDERBLUST
};
