use cantrip_api::*;
use cantrip_mechanics::library::random_of;
use cantrip_oracle as oracle;

/// "Return a creature card at random from your graveyard to your hand" (CR 400.7): the creature cards in your graveyard as the
/// ability resolves, one picked by `random_of`; with none, nothing.
fn return_a_creature_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.graveyard_of(item.controller).into_iter().filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    if let Some(card) = random_of(g, &cards) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}").and(TAP).and(SACRIFICE_THIS),
            return_a_creature_card_at_random,
            "{3}, {T}, Sacrifice this land: Return a creature card at random from your graveyard to your hand.",
        ),
    ],
    ..oracle::HAUNTED_FENGRAF
};
