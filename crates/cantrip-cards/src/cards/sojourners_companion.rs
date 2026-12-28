use cantrip_api::*;
use cantrip_mechanics::{affinity, typecycling};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[typecycling::artifact_landcycling(
        mana("{2}"),
        "Artifact landcycling {2} ({2}, Discard this card: Search your library for an artifact land card, reveal it, put it into your hand, then shuffle.)",
    )],
    ..oracle::SOJOURNERS_COMPANION
};
