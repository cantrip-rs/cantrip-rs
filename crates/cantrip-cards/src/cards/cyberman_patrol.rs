use cantrip_api::*;
use cantrip_mechanics::{afflict, statics};
use cantrip_oracle as oracle;

/// "Artifact creatures you control have afflict 3" (CR 702.130a, 613.1f), this one among them; each instance triggers
/// separately (CR 702.130b).
pub static CARD: CardDef = CardDef {
    delayed: &[afflict::trigger::<3>("Afflict 3")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_artifact_creatures,
        statics::grant_delayed_ability,
        "Artifact creatures you control have afflict 3.",
    )],
    ..oracle::CYBERMAN_PATROL
};
