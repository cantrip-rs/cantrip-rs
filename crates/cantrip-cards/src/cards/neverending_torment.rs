use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, epic, library, targets};
use cantrip_oracle as oracle;

/// "Search target player's library for X cards, where X is the number of cards in your hand, and exile them. Then that player
/// shuffles." (CR 701.23d, 608.2h: your hand as this resolves, a copy's as the copy does.) Then epic (CR 702.50a).
fn exile_as_many_as_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = cards_in_hand(g, item.controller) as u32;
    library::exile_cards_from_target_players_library(g, item, cards)?;
    epic::epic(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], exile_as_many_as_your_hand), delayed: &[epic::TRIGGER], ..oracle::NEVERENDING_TORMENT };
