use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];

/// "Whenever you cycle another card for the first time each turn" (CR 603.2c): a cycling by its controller with no cycling by
/// that player earlier this turn. The history ends just before the event judged, so an earlier `Event::Cycled` this turn is the
/// only thing that makes it not the first. Its trigger functions only on the battlefield, where it can't be the card cycled, so
/// the card cycled is always another one.
fn you_cycle_a_card_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Cycled { player, .. } if player == me.controller => {
            let cycled_earlier = q
                .history()
                .select(EventQuery::kind(EventMask::CYCLED).this_turn())
                .any(|r| matches!(r.event, Event::Cycled { player: p, .. } if p == me.controller));
            if cycled_earlier {
                None
            } else {
                Fired::PLAIN
            }
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
        triggered(
            when_asked(EventMask::CYCLED, you_cycle_a_card_first_time_each_turn).for_the_first_time(),
            tokens::create_human_soldiers::<1>,
            "Whenever you cycle another card for the first time each turn, create a 1/1 white Human Soldier creature token.",
        ),
    ],
    ..oracle::VALIANT_RESCUER
};
