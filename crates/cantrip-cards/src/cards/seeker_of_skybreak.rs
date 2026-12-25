use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::untap_targets, "{T}: Untap target creature.").targets(&[targets::CREATURE])],
    ..oracle::SEEKER_OF_SKYBREAK
};
