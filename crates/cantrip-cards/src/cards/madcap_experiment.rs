use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::reveal_until_artifact_onto_battlefield_rest_to_bottom_then_damage),
    ..oracle::MADCAP_EXPERIMENT
};
