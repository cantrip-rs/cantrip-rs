use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// The artifacts sacrificed may include this creature: it is an artifact.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{T}").and(sacrifice(3, targets::filters::artifact)), library::search_for_an_artifact_onto_the_battlefield, "{T}, Sacrifice three artifacts: Search your library for an artifact card, put it onto the battlefield, then shuffle.")],
    ..oracle::KULDOTHA_FORGEMASTER
};
