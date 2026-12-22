use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W/U}, {Q}"), effects::tap_targets, "{1}{W/U}, {Q}: Tap target creature.").targets(&[targets::CREATURE])],
    ..oracle::SILKBIND_FAERIE
};
