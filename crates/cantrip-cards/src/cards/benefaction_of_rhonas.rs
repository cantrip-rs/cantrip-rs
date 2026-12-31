use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Reveal the top five cards of your library. You may put a creature card and/or an enchantment card from among them into your
/// hand. Put the rest into your graveyard."
fn reveal_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_take_a_card_and_or_a_card(g, item, 5, select::CREATURE_CARD, select::ENCHANTMENT_CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], reveal_five), ..oracle::BENEFACTION_OF_RHONAS };
