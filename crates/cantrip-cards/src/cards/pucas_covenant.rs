use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with a counter on it dies" (CR 603.10a, 122.1), not at all once its controller has returned a
/// card with it this turn (CR 603.2h). The trigger is about the creature and carries how many counters of every kind it had as it
/// last was (CR 608.2h).
fn creature_you_control_with_a_counter_dies_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).has_counters() => {
            let counters = q.obj(*old).counter_kinds().map(|(_, n)| n.max(0) as u32).sum();
            Some(Fired { subject: Target::Object(*old), data: [counters, 0] })
        }
        _ => None,
    }
}

/// "Another target permanent card with mana value less than or equal to the number of counters on that creature from your
/// graveyard" (CR 115.1, 202.3): other than the card that creature became.
fn another_permanent_card_within_the_counters(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let (Target::Object(card), Target::Object(creature)) = (t, q.event_subject()) else { return false };
    !q.found_all_after_move(creature).contains(&card) && targets::permanent_card_in_your_graveyard_with_mana_value_at_most(q, asker, t, q.event_data()[0])
}

const RETURN: Question = Question::new("Return", "return the permanent card to your hand?", "You may do this only once each turn", "Return it", "Leave it");

/// "You may return [the target] ... to your hand. Do this only once each turn." (CR 603.2h, 608.2d): only the return spends the turn.
fn may_return_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().done_by(item) {
        return Ok(());
    }
    if targets::object(g, item, 0).is_none() || !ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN))? {
        return Ok(());
    }
    g.note_done(item);
    effects::return_first_target_to_hand(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_you_control_with_a_counter_dies_unless_done),
        may_return_once_each_turn,
        "Whenever a creature you control with a counter on it dies, you may return another target permanent card with mana value less than or equal to the number of counters on that creature from your graveyard to your hand. Do this only once each turn.",
    )
    .targets(&[target(another_permanent_card_within_the_counters)])],
    ..oracle::PUCAS_COVENANT
};
