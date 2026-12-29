use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Count the number of cards in your library. Your life total becomes that number." (CR 119.5): counted once as the spell resolves;
/// you gain or lose the difference, so while you can't gain life a lower total stays as it is (CR 119.7).
fn life_becomes_library_size(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.state().library_cards(item.controller).count() as i32;
    g.set_life_total(item.controller, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], life_becomes_library_size), ..oracle::INVINCIBLE_HYMN };
