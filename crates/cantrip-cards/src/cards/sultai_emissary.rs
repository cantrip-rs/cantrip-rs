use cantrip_api::*;
use cantrip_mechanics::{manifest, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, manifest::controller_manifests, "When this creature dies, manifest the top card of your library.")],
    ..oracle::SULTAI_EMISSARY
};
