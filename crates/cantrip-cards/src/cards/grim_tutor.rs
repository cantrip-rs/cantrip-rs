use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Search your library for a card, put that card into your hand, then shuffle. You lose 3 life." (CR 701.23, 119.3).
/// The search is the shared one; the life is lost after it, as the second sentence.
fn search_then_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_a_card_to_hand(g, item)?;
    g.lose_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_then_lose_life), ..oracle::GRIM_TUTOR };
