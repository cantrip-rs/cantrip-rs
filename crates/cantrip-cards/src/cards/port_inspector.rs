use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("LookAtHand", "look at defending player's hand?", "Chosen as Port Inspector's ability resolves", "Look", "Don't");

/// "You may look at defending player's hand" (CR 701.20e, 508.5): the player this creature attacked, or the one who controls the
/// planeswalker or protects the battle it attacked, also once it has left combat. Its controller alone sees the hand.
fn may_look_at_defending_players_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let hand = g.state().zone(Zone::hand(defending)).to_vec();
        g.look_at(item.controller, &hand);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        may_look_at_defending_players_hand,
        "Whenever this creature becomes blocked, you may look at defending player's hand.",
    )],
    ..oracle::PORT_INSPECTOR
};
