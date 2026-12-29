use cantrip_api::*;
use cantrip_mechanics::{affinity, top_of_library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Reveal the top three cards of your library. Put all artifact cards revealed this way into your hand and the rest into your
/// graveyard" (CR 701.20a, 404.3): every artifact card is taken, so nothing is chosen.
fn reveal_three_for_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 3);
    g.reveal(you, &revealed);
    let (artifacts, rest): (Vec<ObjectId>, Vec<ObjectId>) = revealed.iter().partition(|&&card| g.chars(card).is(CardType::Artifact));
    g.return_to_hand_revealed(&artifacts);
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_three_for_artifacts,
        "When this creature enters, reveal the top three cards of your library. Put all artifact cards revealed this way into your hand and the rest into your graveyard.",
    )],
    ..oracle::CHROMESCALE_DRAKE
};
