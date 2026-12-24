use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target player exiles all cards from their hand face down. At the beginning of the end step of that player's next turn, that
/// player returns those cards to their hand." The cards are exiled face down (CR 406.3), and the delayed ability is set up about
/// the new objects they became (CR 603.7c), waiting for the end step of the target's own next turn (CR 603.7).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let exiled = g.exile_face_down(&hand, Some(g.linked(item)));
    g.delayed_trigger_about(
        DelayedWhen::StepOfNextTurn { step: Step::End, of: Some(player) },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        &exiled,
    );
    Ok(())
}

/// The cards exiled this way that are still exiled come back to their owner's hand: one that has left exile since is another
/// object (CR 400.7), so it stays where it went.
fn give_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::still_exiled(g, g.event_objects(item));
    g.return_to_hand(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    delayed: &[delayed_trigger(give_back, "At the beginning of the end step of that player's next turn, that player returns those cards to their hand.")],
    ..oracle::SUPPRESS
};
