use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all legendary creature cards from your graveyard to your hand" (CR 400.3, 608.2b): every one there as this resolves,
/// together. The sacrifice is part of the cost, so this creature is already in the graveyard; it is not legendary and stays.
fn return_legendary_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g
        .state()
        .graveyard_cards(item.controller)
        .filter(|&card| g.chars(card).is(CardType::Creature) && g.chars(card).supertypes.legendary)
        .collect();
    g.return_to_hand(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}").and(SACRIFICE_THIS),
        return_legendary_creatures,
        "Guardian Protocols \u{2014} {3}{B}, Sacrifice this creature: Return all legendary creature cards from your graveyard to your hand.",
    )],
    ..oracle::LYCHGUARD
};
