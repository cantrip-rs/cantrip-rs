use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, reveal the top card of your library. If it's an artifact card, put it into your hand. Otherwise,
/// put it into your graveyard." (CR 701.20a, 400.3): the card is revealed whatever it is, and an empty library reveals nothing.
fn reveal_top_artifact_to_hand_else_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[top]);
    if g.chars(top).is(CardType::Artifact) {
        g.return_to_hand_revealed(&[top]);
    } else {
        g.put_into_graveyard(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, reveal_top_artifact_to_hand_else_graveyard, "When this creature enters, reveal the top card of your library. If it's an artifact card, put it into your hand. Otherwise, put it into your graveyard.")],
    ..oracle::NEUROK_FAMILIAR
};
