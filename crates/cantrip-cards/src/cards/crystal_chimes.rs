use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all enchantment cards from your graveyard to your hand" (CR 400.3): every one there as this resolves, together;
/// Crystal Chimes, sacrificed as a cost, is an artifact card and stays.
fn return_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.state().graveyard_cards(item.controller).filter(|&card| g.chars(card).is(CardType::Enchantment)).collect();
    g.return_to_hand(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP).and(SACRIFICE_THIS),
        return_enchantments,
        "{3}, {T}, Sacrifice this artifact: Return all enchantment cards from your graveyard to your hand.",
    )],
    ..oracle::CRYSTAL_CHIMES
};
