use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, effects};
use cantrip_oracle as oracle;

/// "Each player draws three cards, then discards three cards at random." Every player draws (in turn order from the active player),
/// then each player's three random cards are picked from the hand they have then, and all of them are discarded together (CR 701.9b).
/// A player with fewer than three cards discards them all.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_draws::<3>(g, item)?;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut discarded = Vec::new();
    for player in players {
        discarded.extend(cards_at_random_from_hand(g, player, 3));
    }
    g.discard_at_random(&discarded, false);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BURNING_INQUIRY };
