use cantrip_api::*;
use cantrip_mechanics::{affinity, library};
use cantrip_oracle as oracle;

/// "Look at the top seven cards of your library. You may reveal up to two artifact cards from among them and put them into your hand.
/// Put the rest on the bottom of your library in a random order" (CR 701.20, 401.4): the look takes zero to two artifact cards, the
/// rest go to the bottom in a random order.
fn look_at_top_seven_take_up_to_two_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 7, (0, 2), true, |c| c.is(CardType::Artifact), library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    spell: spell(&[], look_at_top_seven_take_up_to_two_artifacts),
    ..oracle::REALITY_HEIST
};
