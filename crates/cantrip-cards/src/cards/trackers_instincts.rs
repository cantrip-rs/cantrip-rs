use cantrip_api::*;
use cantrip_mechanics::{flashback, library};
use cantrip_oracle as oracle;

/// "Reveal the top four cards of your library. Put a creature card from among them into your hand and the rest into your graveyard."
/// (CR 701.20a, 609.3): with a creature card among them one must be taken, and with none all four go to the graveyard.
fn trackers_instincts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::top_take_one_rest_to_graveyard(g, item.controller, item.object, 4, true, (1, 1), |c| c.is(CardType::Creature))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], trackers_instincts),
    ways: &[flashback::way(cost("{2}{U}"), "Flashback {2}{U}")],
    ..oracle::TRACKERS_INSTINCTS
};
