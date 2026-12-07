use cantrip_api::*;
use cantrip_mechanics::effects::draw;
use cantrip_oracle as oracle;

/// "Whenever you put a counter on a creature you control" (CR 122.6, 603.2c): a counter of any kind. The player who put it is the event's,
/// so a counter an opponent puts on your creature does not trigger it, and a counter put on a creature you do not control does not either.
/// A creature is a creature permanent (CR 109.2): the event's `types`, what it was as the counter was put, which a card in another
/// zone has none of - the time counters Taigam, Master Opportunist or suspend put on your creature card in exile are on no creature.
/// Its trigger event is a single counter, so it triggers once for each counter put (`Trigger::each_counter`); "this ability triggers
/// only once each turn" lets only the first of them.
fn you_put_a_counter_on_a_creature_you_control(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, by, types, .. }
            if *by == q.controller(source) && q.controller(*object) == q.controller(source) && types.has(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::COUNTERS, you_put_a_counter_on_a_creature_you_control).each_counter(),
        |g, item| draw(g, item, 1),
        "Whenever you put a counter on a creature you control, draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::MIKEY_LEO_CHAOS_ORDER
};
