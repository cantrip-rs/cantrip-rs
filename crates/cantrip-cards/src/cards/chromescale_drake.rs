use cantrip_api::*;
use cantrip_mechanics::{affinity, library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Reveal the top three cards of your library. Put all artifact cards revealed this way into your hand and the rest into your
/// graveyard" (CR 701.20a, 404.3): every artifact card is taken, so nothing is chosen.
fn reveal_three_for_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_all_to_hand_rest_to_graveyard(g, item.controller, 3, |c| c.is(CardType::Artifact));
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
