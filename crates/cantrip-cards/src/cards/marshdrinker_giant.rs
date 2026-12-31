use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target Island or Swamp an opponent controls" (CR 115.1, 205.3i, 109.5): a permanent with the land type Island or Swamp whose
/// controller is an opponent of the Giant's controller.
fn island_or_swamp_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Island, Subtype::Swamp])
        && (targets::PERMANENT_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
}

/// "When this creature enters, destroy target Island or Swamp an opponent controls." (CR 603.6a, 701.8).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, destroy target Island or Swamp an opponent controls.",
    )
    .targets(&[target(island_or_swamp_an_opponent_controls)])],
    ..oracle::MARSHDRINKER_GIANT
};
