use cantrip_api::*;
use cantrip_mechanics::{choose, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top five cards of your library. An opponent chooses a creature card from among them. Put that card onto the battlefield
/// and the rest into your graveyard." (CR 701.20a, 608.2c-d): the opponent is one you choose as it resolves; with one creature card
/// revealed it is that one, and with none all the cards go to the graveyard (CR 609.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 5);
    g.reveal(you, &revealed);
    let creatures: Vec<ObjectId> = revealed.iter().copied().filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    let chosen = choose::opponent_chooses_one(g, you, item.object, Purpose::PutOntoBattlefield, creatures)?;
    if let Some(card) = chosen {
        g.put_onto_battlefield(card, you, false)?;
    }
    let rest: Vec<ObjectId> = revealed.into_iter().filter(|&card| Some(card) != chosen).collect();
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ANIMAL_MAGNETISM };
