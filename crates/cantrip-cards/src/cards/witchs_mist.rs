use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{B}, {T}: Destroy target creature that was dealt damage this turn." (CR 602.1, 115.1, 120.2, 701.8a): an activated ability
/// that taps the enchantment as a cost (CR 602.2b); its target is a creature any player controls that was dealt damage this turn
/// (targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN), judged as it is chosen and again as it resolves, and destroyed on
/// resolution if it is still a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(TAP),
        effects::destroy_first_target,
        "{2}{B}, {T}: Destroy target creature that was dealt damage this turn.",
    )
    .targets(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN])],
    ..oracle::WITCHS_MIST
};
