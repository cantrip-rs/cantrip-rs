use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Tap all creatures target opponent controls" (CR 701.26a, 115.1): every creature the chosen player controls as the effect
/// resolves, tapped together. A player target that is no longer legal does nothing.
fn tap_all_creatures_target_opponent_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else {
        return Ok(());
    };
    let creatures: Vec<ObjectId> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .collect();
    g.tap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        tap_all_creatures_target_opponent_controls,
        "When this creature enters, tap all creatures target opponent controls.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::TEMPEST_CALLER
};
