use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may_enter, triggers};
use cantrip_oracle as oracle;

static RETURN_IT: Question =
    Question::new("ReturnToBattlefield", "return that card to the battlefield under your control?", "", "Return it", "Leave it");

/// "You may return that card to the battlefield under your control" (CR 400.7e, 608.2d): the card the creature became in the
/// graveyard (each of them, for a merged permanent). Nobody is asked if it is no longer there.
fn may_return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let cards = g.found_all_after_move(creature);
    let entering: Vec<(ObjectId, PlayerId)> = cards.into_iter().map(|card| (card, item.controller)).collect();
    if !ask_may_enter(g, item.controller, item.object, &entering, Purpose::Ask(&RETURN_IT))? {
        return Ok(());
    }
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::creature_an_opponent_controls_with_counter_dies::<{ CounterKind::MinusOne as usize }>),
        may_return_that_card,
        "Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may return that card to the battlefield under your control.",
    )],
    ..oracle::NECROSKITTER
};
