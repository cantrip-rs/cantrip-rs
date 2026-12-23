use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers::YOU_ATTACK};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Whenever you attack, up to one target attacking creature can't be blocked this turn. Return that creature to its
/// owner's hand at the beginning of the next end step." The attacking creature gets a can't-be-blocked effect for the rest
/// of the turn (CR 509.1b: the defending player can't declare blockers for it). Then a delayed triggered ability returns
/// that object to its owner's hand at the beginning of the next end step (CR 603.7a), and nothing if it has left the
/// battlefield by then (CR 603.7c, 400.7). With no target chosen ("up to one"), nothing happens.
fn alora(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_cant_be_blocked_this_turn(g, item)?;
    g.end_sentence();
    delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOU_ATTACK, alora, "Whenever you attack, up to one target attacking creature can't be blocked this turn. Return that creature to its owner's hand at the beginning of the next end step.")
        .targets(&[up_to_one(targets::attacking_creature_filter)])],
    delayed: &[delayed_trigger(delayed::return_subject_to_hand, "Return that creature to its owner's hand.")],
    ..oracle::ALORA_MERRY_THIEF
};
