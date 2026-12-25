use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Choose a creature card at random from target opponent's graveyard. Put that card onto the battlefield under your control"
/// (CR 110.2a): the card is chosen as the ability resolves, among the creature cards there then (ruling 2011-09-22); only the
/// opponent is targeted.
fn put_a_random_creature_card_from_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let mut creatures: Vec<ObjectId> = g.state().graveyard_cards(opponent).collect();
    creatures.retain(|&card| g.chars(card).is(CardType::Creature));
    if let Some(card) = library::random_of(g, &creatures) {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

/// Flying and vigilance are core keywords (CR 702.9, 702.20).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        put_a_random_creature_card_from_their_graveyard,
        "{T}: Choose a creature card at random from target opponent's graveyard. Put that card onto the battlefield under your control.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::TARIEL_RECKONER_OF_SOULS
};
