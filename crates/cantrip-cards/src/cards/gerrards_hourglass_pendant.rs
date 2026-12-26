use cantrip_api::*;
use cantrip_mechanics::{history, statics};
use cantrip_oracle as oracle;

/// "Return to the battlefield tapped all artifact, creature, enchantment, and land cards in your graveyard that were put there from the
/// battlefield this turn" (CR 400.7): together, under your control.
fn return_what_was_put_there_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards = history::artifacts_creatures_enchantments_and_lands_put_into_graveyard_from_battlefield_this_turn(g, you);
    if !cards.is_empty() {
        g.put_all_onto_battlefield_by(&cards.into_iter().map(|card| (card, you, true, you)).collect::<Vec<_>>(), &[])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    turn_begin: &[statics::PLAYERS_SKIP_EXTRA_TURNS],
    abilities: &[ability(
        cost("{4}, {T}").and(EXILE_THIS),
        return_what_was_put_there_this_turn,
        "{4}, {T}, Exile Gerrard's Hourglass Pendant: Return to the battlefield tapped all artifact, creature, enchantment, and land cards in your graveyard that were put there from the battlefield this turn.",
    )],
    ..oracle::GERRARDS_HOURGLASS_PENDANT
};
