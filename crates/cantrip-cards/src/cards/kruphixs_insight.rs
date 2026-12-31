use cantrip_api::*;
use cantrip_mechanics::library::reveal_top_take_any_rest_to_graveyard;
use cantrip_oracle as oracle;

/// "Reveal the top six cards of your library. Put up to three enchantment cards from among them into your hand and the rest of the
/// revealed cards into your graveyard." (CR 701.20a, 404.3)
fn insight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    reveal_top_take_any_rest_to_graveyard(g, item.controller, item.object, 6, 3, |chars| chars.is(CardType::Enchantment))
}

pub static CARD: CardDef = CardDef { spell: spell(&[], insight), ..oracle::KRUPHIXS_INSIGHT };
