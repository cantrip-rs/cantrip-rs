use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets};
use cantrip_oracle as oracle;

/// "{T}: Untap target artifact or creature" (CR 602.2, 701.26b): the target is chosen on activation; one gone is not untapped (CR 608.2b).
/// Morph {U} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[ability(TAP, effects::untap_targets, "{T}: Untap target artifact or creature.").targets(&[targets::ARTIFACT_OR_CREATURE])],
    ..oracle::APHETTO_ALCHEMIST
};
