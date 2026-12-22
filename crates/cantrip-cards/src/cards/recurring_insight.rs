use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, targets};
use cantrip_oracle as oracle;

/// "Draw cards equal to the number of cards in target opponent's hand." The count is taken as the spell resolves (CR 608.2h);
/// nothing if the opponent is no longer a legal target (CR 608.2b).
fn draw_as_many_as_in_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let cards = cards_in_hand(g, opponent) as u32;
    g.draw(item.controller, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], draw_as_many_as_in_their_hand),
    rebound: true,
    ..oracle::RECURRING_INSIGHT
};
