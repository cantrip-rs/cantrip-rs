use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("ExileTwoCreatureCards", "exile two creature cards from your graveyard?", "If you do, draw a card", "Exile two creature cards", "Don't exile");

/// "You may exile two creature cards from your graveyard. If you do, draw a card" (CR 608.2d, 118.12): offered only with two creature
/// cards there as it resolves (CR 118.3), and both or neither are exiled.
fn may_exile_two_creature_cards_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    if creatures.len() < 2 || !effects::ask_may(g, you, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let chosen = choose::select(g, you, item.object, Purpose::Exile, creatures, select::creature_cards(select::exactly(2)))?;
    g.exile_all(&chosen);
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_exile_two_creature_cards_to_draw,
        "When this creature enters, you may exile two creature cards from your graveyard. If you do, draw a card.",
    )],
    ..oracle::SKYWARP_SKAAB
};
