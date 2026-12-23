use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "from an artifact source" (CR 113.7a): the types an artifact source has, as the ability's source last existed.
const ARTIFACT_SOURCE: u16 = TypeSet::of(&[CardType::Artifact]).0;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{R}").and(TAP),
        copy::copy_target_ability,
        "{U}{R}, {T}: Copy target activated or triggered ability you control from an artifact source. You may choose new targets for the copy.",
    )
    .targets(&[target(targets::your_ability_from_a_source_of_types::<ARTIFACT_SOURCE>)])],
    ..oracle::TAWNOS_URZAS_APPRENTICE
};
