use cantrip_api::*;
use cantrip_mechanics::{choose, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top three cards of your library. An opponent chooses one of them. Put that card into your graveyard and the rest into
/// your hand." (CR 701.20a, 608.2c-d): the opponent is one you choose as it resolves; with a single card left it is that one.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 3);
    g.reveal(you, &revealed);
    let chosen = choose::opponent_chooses_one(g, you, item.object, Purpose::PutIntoGraveyard, revealed.clone())?;
    g.put_into_graveyard(chosen.as_slice());
    let rest: Vec<ObjectId> = revealed.into_iter().filter(|&card| Some(card) != chosen).collect();
    g.return_to_hand_revealed(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MURMURS_FROM_BEYOND };
