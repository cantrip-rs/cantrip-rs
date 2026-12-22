use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with};
use cantrip_oracle as oracle;

/// "Whenever another creature you control leaves the battlefield, if it had one or more counters on it" (CR 603.6c, 603.10a, 122.1):
/// looked back on, so the creature is judged as it last was on the battlefield, under the controller it last had, with any
/// counter (any kind, CR 122.1) on it. The intervening "if" is then met only by a creature that had a counter.
fn another_creature_with_a_counter_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if *old != me.source
                && from.is(ZoneKind::Battlefield)
                && q.chars(*old).is(CardType::Creature)
                && q.obj(*old).controller == me.controller
                && effects::counters_on(q, *old) > 0 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Yannik, Scavenging Sentinel",
            "Partner with Yannik, Scavenging Sentinel (When this creature enters, target player may put Yannik into their hand from their library, then shuffle.)"
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_creature_with_a_counter_leaves),
            effects::draw_a_card_and_lose_1_life,
            "Whenever another creature you control leaves the battlefield, if it had one or more counters on it, you draw a card and you lose 1 life.",
        ),
    ],
    ..oracle::NIKARA_LAIR_SCAVENGER
};
