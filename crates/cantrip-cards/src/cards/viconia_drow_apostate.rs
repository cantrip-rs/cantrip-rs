use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, library, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "If there are four or more creature cards in your graveyard" (CR 603.4): asked as the ability would trigger and as it resolves.
fn four_creature_cards_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    creature_cards_in_graveyard(q, asker.controller) >= 4
}

/// "Return a creature card at random from your graveyard to your hand": one of the creature cards there as the ability resolves.
fn return_a_random_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.graveyard_of(item.controller).iter().copied().filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    if let Some(card) = library::random_of(g, &creatures) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        return_a_random_creature_card,
        "At the beginning of your upkeep, if there are four or more creature cards in your graveyard, return a creature card at random from your graveyard to your hand.",
    )
    .condition(four_creature_cards_in_your_graveyard)],
    ..oracle::VICONIA_DROW_APOSTATE
};
