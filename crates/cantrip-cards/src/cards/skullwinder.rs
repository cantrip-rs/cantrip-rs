use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, return target card from your graveyard to your hand, then choose an opponent. That player
/// returns a card from their graveyard to their hand." The first return is targeted, and once its only target is no
/// longer legal the ability does not resolve (CR 608.2b), so no opponent is chosen either. The opponent is chosen
/// as the ability resolves, not targeted (CR 608.2d), and asked even when there is only one (`choose::player`). The second
/// return is not targeted: the chosen opponent picks a card from their own graveyard, which they must do if they can.
fn return_then_opponent_returns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let Some(opponent) = choose::player(g, item.controller, item.object, opponents, "ReturnsACard", 0)? else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(opponent).collect();
    let chosen = choose::select(g, opponent, item.object, Purpose::ReturnToHand, cards, select::cards(select::exactly(1)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, return_then_opponent_returns, "When this creature enters, return target card from your graveyard to your hand, then choose an opponent. That player returns a card from their graveyard to their hand.")
        .targets(&[targets::CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::SKULLWINDER
};
