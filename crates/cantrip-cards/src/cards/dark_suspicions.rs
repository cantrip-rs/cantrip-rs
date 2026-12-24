use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, triggers};
use cantrip_oracle as oracle;

/// "That player loses X life, where X is the number of cards in that player's hand minus the number of cards in your hand"
/// (CR 119.3): X is worked out as the ability resolves (CR 608.2h), and a negative X loses no life (CR 107.1b).
fn that_player_loses_hand_difference(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let theirs = cards_in_hand(g, player) as i32;
    let yours = cards_in_hand(g, item.controller) as i32;
    g.lose_life(player, theirs - yours);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        that_player_loses_hand_difference,
        "At the beginning of each opponent's upkeep, that player loses X life, where X is the number of cards in that player's hand minus the number of cards in your hand.",
    )],
    ..oracle::DARK_SUSPICIONS
};
