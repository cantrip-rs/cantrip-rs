use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player reveals their hand. You gain life equal to the number of cards in that player's hand." (CR 701.20a, 608.2c,
/// 608.2h): the hand is shown to every player, then counted as the second sentence is carried out. The player may be the
/// caster.
fn warrant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.reveal(player, &hand);
    g.end_sentence();
    let cards = g.state().zone(Zone::hand(player)).len() as i32;
    g.gain_life(item.controller, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], warrant), ..oracle::SEARCH_WARRANT };
