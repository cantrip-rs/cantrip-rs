use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, library, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, exile target permanent card from your graveyard. You may play that card for as long as it remains
/// exiled" (CR 406.2, 400.7). Its controller may play it - a land too, as a land is played (CR 305.1) - at the usual timing and
/// costs, for as long as it stays in exile. Nothing is given if the card did not stay in exile as the exile was made.
fn exile_it_and_you_may_play_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    if library::is_still_exiled(g, exiled) {
        g.allow_play(exiled, you, PlayGrant { lands: true, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_it_and_you_may_play_it,
        "When this creature enters, exile target permanent card from your graveyard. You may play that card for as long as it remains exiled.",
    )
    .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD])],
    cost_changes: &[cost_reduction::spells_you_cast_from_outside_your_hand_cost_less::<1>],
    ..oracle::SAVVY_TRADER
};
