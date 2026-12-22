use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls with a -1/-1 counter on it dies" (CR 700.4, 603.10a): one that had such a counter on
/// it as it last was on the battlefield. The ability is about that creature.
fn opponents_creature_with_a_minus_one_counter_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).counters(CounterKind::MinusOne) > 0 => {
            triggers::creature_an_opponent_controls_dies(q, me, event)?;
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

static RETURN_IT: Question =
    Question::new("ReturnToBattlefield", "return that card to the battlefield under your control?", "", "Return it", "Leave it");

/// "You may return that card to the battlefield under your control" (CR 400.7e, 608.2d): the card the creature became in the
/// graveyard (each of them, for a merged permanent). Nobody is asked if it is no longer there.
fn may_return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let cards = g.found_all_after_move(creature);
    if cards.is_empty() || !ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN_IT))? {
        return Ok(());
    }
    let entering: Vec<(ObjectId, PlayerId)> = cards.into_iter().map(|card| (card, item.controller)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, opponents_creature_with_a_minus_one_counter_dies),
        may_return_that_card,
        "Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may return that card to the battlefield under your control.",
    )],
    ..oracle::NECROSKITTER
};
