use cantrip_api::*;
use cantrip_mechanics::{effects, renown};
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes renowned" (CR 702.112b, 603.2): this creature included.
fn a_creature_you_control_becomes_renowned(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Renowned { permanent, .. } if q.controller(*permanent) == me.controller && q.chars(*permanent).is(CardType::Creature) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        renown::renown::<2>("Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two +1/+1 counters on it and it becomes renowned.)"),
        triggered(
            when_asked(EventMask::RENOWNED, a_creature_you_control_becomes_renowned),
            |g, item| effects::draw(g, item, 1),
            "Whenever a creature you control becomes renowned, draw a card.",
        ),
    ],
    ..oracle::VALERON_WARDENS
};
