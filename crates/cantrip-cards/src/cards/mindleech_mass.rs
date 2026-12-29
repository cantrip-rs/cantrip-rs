use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{choose, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("LookAtHand", "look at that player's hand?", "Then you may cast a spell from it for free", "Look", "Don't");

/// "you may look at that player's hand. If you do, you may cast a spell from among those cards without paying its mana cost."
/// (CR 701.20e, 608.2d, 608.2g, 118.9): the controller alone sees the hand and casts, as the ability resolves, whatever the
/// card's timing. A land is no spell.
fn may_look_and_cast_one_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.look_at(item.controller, &hand);
    choose::cast_up_to_free(g, item.controller, item.object, &hand, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        may_look_and_cast_one_free,
        "Whenever this creature deals combat damage to a player, you may look at that player's hand. If you do, you may cast a spell from among those cards without paying its mana cost.",
    )],
    ..oracle::MINDLEECH_MASS
};
