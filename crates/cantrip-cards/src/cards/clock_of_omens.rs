use cantrip_api::*;
use cantrip_mechanics::{effects, targets, untapped_artifact_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::tap_untapped(2, untapped_artifact_you_control),
        effects::untap_targets,
        "Tap two untapped artifacts you control: Untap target artifact.",
    )
    .targets(&[targets::ARTIFACT])],
    ..oracle::CLOCK_OF_OMENS
};
