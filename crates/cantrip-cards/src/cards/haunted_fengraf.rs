use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Return a creature card at random from your graveyard to your hand." (CR 608.2c): no target, so the card is picked as the
/// ability resolves from the creature cards then in the graveyard; nothing with none there.
fn return_a_creature_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.state().graveyard_cards(item.controller).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    if let Some(card) = library::random_of(g, &creatures) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}, {T}").and(SACRIFICE_THIS),
            return_a_creature_card_at_random,
            "{3}, {T}, Sacrifice this land: Return a creature card at random from your graveyard to your hand.",
        ),
    ],
    ..oracle::HAUNTED_FENGRAF
};
