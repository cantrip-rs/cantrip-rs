use cantrip_api::*;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell" (CR 603.2), not at all once its controller has done the "do this only once each turn"
/// (CR 603.2h). The spell is the trigger's subject, for "that spell's mana value".
fn noncreature_spell_you_cast_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::noncreature_spell_you_cast_about_it(q, me, event)
}

/// "Target creature card with mana value equal to that spell's mana value from your graveyard" (CR 115.1, 202.3): the spell's with
/// the value chosen for its X (CR 202.3e), and as it last was on the stack once it has left (CR 608.2h); a card's own X is 0 there.
fn creature_card_with_that_spells_mana_value(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    match (t, q.event_subject()) {
        (Target::Object(card), Target::Object(spell)) => {
            targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && q.mana_value(card) == q.mana_value(spell)
        }
        _ => false,
    }
}

const RETURN: Question = Question::new("Return", "return the creature card to your hand?", "You may do this only once each turn", "Return it", "Leave it");

/// "You may return [the target] to your hand. Do this only once each turn." (CR 603.2h, 608.2d): the doing spends the turn, not the
/// triggering, so a "no" leaves it unspent, and a triggering that waited while another was done finds it spent.
fn may_return_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().done_by(item) {
        return Ok(());
    }
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN))? {
        g.note_done(item);
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, noncreature_spell_you_cast_unless_done),
        may_return_once_each_turn,
        "Trace Aether — Whenever you cast a noncreature spell, you may return target creature card with mana value equal to that spell's mana value from your graveyard to your hand. Do this only once each turn.",
    )
    .targets(&[target(creature_card_with_that_spells_mana_value)])],
    ..oracle::KRILE_BALDESION
};
