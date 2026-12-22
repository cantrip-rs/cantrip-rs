use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::first_target_loses_flying, "{T}: Target creature loses flying until end of turn.").targets(&[targets::CREATURE])],
    ..oracle::RADJAN_SPIRIT
};
