use cantrip_api::*;
use cantrip_mechanics::{choose, effects, graveyards, select, targets};
use cantrip_oracle as oracle;

/// −7: "Destroy up to two target creatures. Put up to two creature cards from graveyards onto the battlefield under your control."
/// (CR 608.2c, 110.2a): the cards are chosen after the creatures are destroyed, which can be among them (the ruling), and enter
/// together. With targets chosen and none left legal nothing happens (CR 608.2b).
fn destroy_two_and_take_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::destroy_each_target(g, item)?;
    g.end_sentence();
    let cards: Vec<ObjectId> = graveyards::creature_cards_in_graveyards(g).collect();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, select::creature_cards(select::up_to(2)))?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::target_player_loses_life::<2>, "+1: Target player loses 2 life.").targets(&[targets::PLAYER]),
        ability(loyalty(-1), effects::return_first_target_to_hand, "\u{2212}1: Return target creature card from your graveyard to your hand.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        ability(
            loyalty(-7),
            destroy_two_and_take_two,
            "\u{2212}7: Destroy up to two target creatures. Put up to two creature cards from graveyards onto the battlefield under your control.",
        )
        .targets(&[targets::CREATURE.between(0, 2)]),
    ],
    ..oracle::LILIANA_THE_NECROMANCER
};
