use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_CREATURE_OR_LAND], effects::target_creature_phases_out),
    ..oracle::REALITY_RIPPLE
};
