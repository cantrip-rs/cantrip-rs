use cantrip_api::*;
use cantrip_mechanics::{adapt, effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Permanents you control" (CR 613.1f, layer 6), by control and not ownership, this one included.
fn permanents_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.controller(affected) == q.controller(source)
}

/// The granted ability: one more +1/+1 counter when counters are put on that permanent, once each turn (CR 603.2, 603.2c). It is
/// `delayed` ability 0, which `grant_delayed_ability` gives.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{B}{G}"), adapt::adapt_this::<2>, "{2}{B}{G}: Adapt 2.")],
    delayed: &[triggered(
        triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS,
        effects::plus_one_counter_on_this,
        "Whenever one or more +1/+1 counters are put on this permanent, put an additional +1/+1 counter on it. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    statics: &[static_ability(
        Layer::Ability,
        permanents_you_control,
        statics::grant_delayed_ability,
        "Permanents you control have \"Whenever one or more +1/+1 counters are put on this permanent, put an additional +1/+1 counter on it. This ability triggers only once each turn.\"",
    )],
    ..oracle::CURSED_WOMBAT
};
