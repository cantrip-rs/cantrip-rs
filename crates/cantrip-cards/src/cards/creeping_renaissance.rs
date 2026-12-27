use cantrip_api::*;
use cantrip_mechanics::{choose, flashback};
use cantrip_oracle as oracle;

/// The permanent types the choice offers, in the order of the card's labels.
const PERMANENT_TYPES: [CardType; 6] = [CardType::Artifact, CardType::Battle, CardType::Creature, CardType::Enchantment, CardType::Land, CardType::Planeswalker];

/// "Choose a permanent type. Return all cards of the chosen type from your graveyard to your hand." (CR 110.4, 608.2d): a card of
/// several types is a card of each of them, and all of them are returned together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let chosen = choose::option(g, item.controller, item.object, card, 0..6)?;
    let card_type = PERMANENT_TYPES[usize::from(chosen)];
    let cards: Vec<ObjectId> = g.state().graveyard_cards(item.controller).filter(|&card| g.chars(card).is(card_type)).collect();
    g.return_to_hand(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    labels: &["artifact", "battle", "creature", "enchantment", "land", "planeswalker"],
    ways: &[flashback::way(cost("{5}{G}{G}"), "Flashback {5}{G}{G}")],
    ..oracle::CREEPING_RENAISSANCE
};
