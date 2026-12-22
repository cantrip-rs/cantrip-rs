use cantrip_api::*;
use cantrip_mechanics::{history, library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return a creature card at random from your graveyard to your hand." (CR 603.4): the card is picked as the ability
/// resolves from the creature cards then in the graveyard, Woodland Sleuth itself if it has died; nothing if there is none.
fn return_a_creature_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.state().graveyard_cards(item.controller).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    if let Some(card) = library::random_of(g, &creatures) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_a_creature_card_at_random,
        "Morbid \u{2014} When this creature enters, if a creature died this turn, return a creature card at random from your graveyard to your hand.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::WOODLAND_SLEUTH
};
