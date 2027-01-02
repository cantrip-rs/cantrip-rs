use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a permanent is returned to your hand" (CR 603.10a, 400.7): a permanent that went from the battlefield to the hand of
/// this ability's controller, whoever returned it. A token too, which is in the hand for a moment before it ceases to exist (CR
/// 111.7). A permanent returned to an opponent's hand does not set it off.
fn a_permanent_is_returned_to_your_hand(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { from, to, .. } if from.is(ZoneKind::Battlefield) && to == Zone::hand(me.controller) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_permanent_is_returned_to_your_hand),
        |g, item| effects::may_pay_to_draw(g, item, cost("{1}")),
        "Whenever a permanent is returned to your hand, you may pay {1}. If you do, draw a card.",
    )],
    ..oracle::AZORIUS_AETHERMAGE
};
