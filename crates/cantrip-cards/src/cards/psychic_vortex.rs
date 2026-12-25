use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice a land and discard your hand" (CR 701.21a, 701.9a): the hand also with no land to sacrifice (CR 609.3).
fn sacrifice_a_land_and_discard_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Land))?;
    g.discard_hand(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::DrawACard,
            "Cumulative upkeep—Draw a card. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::YOUR_END_STEP, sacrifice_a_land_and_discard_your_hand, "At the beginning of your end step, sacrifice a land and discard your hand."),
    ],
    ..oracle::PSYCHIC_VORTEX
};
