use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS),
        effects::plus_one_counter_on_target_that_becomes_an_artifact,
        "{T}, Sacrifice this artifact: Put a +1/+1 counter on target nonartifact creature. That creature becomes an artifact in addition to its other types.",
    ).targets(&[targets::NONARTIFACT_CREATURE])],
    ..oracle::ASHNODS_TRANSMOGRANT
};
