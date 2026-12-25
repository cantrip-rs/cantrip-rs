use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Put onto the battlefield under your control all creature cards in all graveyards that were put there from the battlefield
/// this turn": the cards still there since (`history::put_into_graveyard_from_battlefield_this_turn`, CR 400.7), of every
/// player's graveyard, that are creature cards now - a card that only was a creature on the battlefield is not one. They enter
/// together (CR 110.2a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let entering: Vec<(ObjectId, PlayerId)> = players
        .into_iter()
        .flat_map(|player| history::put_into_graveyard_from_battlefield_this_turn(g, player))
        .filter(|&card| g.chars(card).is(CardType::Creature))
        .map(|card| (card, item.controller))
        .collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::THRILLING_ENCORE
};
