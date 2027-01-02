use cantrip_api::*;
use cantrip_mechanics::statics::{have_hexproof, other_artifact_creatures_you_control};
use cantrip_oracle as oracle;

/// "Protector — Other artifact creatures you control have hexproof." (CR 702.11, 613.1f, layer 6): the artifact creatures under the
/// source's controller's control other than this one, the same filter Chief of the Foundry's pump uses.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        other_artifact_creatures_you_control,
        have_hexproof,
        "Protector — Other artifact creatures you control have hexproof.",
    )],
    ..oracle::CRYPTOTHRALL
};
