use cantrip_api::*;
use cantrip_mechanics::effects::ask_may_enter;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{counters, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on each of up to two target creatures." (CR 122.1a, 601.2c, 608.2b): on the targets still legal, together.
fn a_minus_one_counter_on_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters::one_on_each_target::<{ CounterKind::MinusOne as usize }>(g, item)
}

/// "Whenever a creature an opponent controls with a -1/-1 counter on it dies" (CR 603.10a), not at all once its controller has put a
/// card onto the battlefield with it this turn (CR 603.2h).
fn opponents_creature_with_a_minus_one_counter_dies_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::creature_an_opponent_controls_with_counter_dies::<{ CounterKind::MinusOne as usize }>(q, me, event)
}

const PUT_IT: Question = Question::new(
    "ReturnToBattlefield",
    "put that card onto the battlefield under your control?",
    "You may do this only once each turn",
    "Put it onto the battlefield",
    "Leave it",
);

/// "You may put that card onto the battlefield under your control. Do this only once each turn." (CR 400.7e, 603.2h, 608.2d): the
/// card in the graveyard it went to (every card of a merged permanent). The turn is spent only by putting it: a "no", or a card
/// that can't be put, leaves it, and a triggering that waited while another was done finds it spent.
fn may_put_that_card_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().done_by(item) {
        return Ok(());
    }
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let cards = g.found_all_after_move(creature);
    let entering: Vec<(ObjectId, PlayerId)> = cards.into_iter().map(|card| (card, item.controller)).collect();
    if !ask_may_enter(g, item.controller, item.object, &entering, Purpose::Ask(&PUT_IT))? {
        return Ok(());
    }
    if !g.put_all_onto_battlefield(&entering)?.is_empty() {
        g.note_done(item);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            a_minus_one_counter_on_each_target,
            "When The Reaper enters, put a -1/-1 counter on each of up to two target creatures.",
        )
        .targets(&[targets::CREATURE.between(0, 2)]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, opponents_creature_with_a_minus_one_counter_dies_unless_done),
            may_put_that_card_once_each_turn,
            "Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may put that card onto the battlefield under your control. Do this only once each turn.",
        ),
    ],
    ..oracle::THE_REAPER_KING_NO_MORE
};
