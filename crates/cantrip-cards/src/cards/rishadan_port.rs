use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}").and(TAP), effects::tap_targets, "{1}, {T}: Tap target land.").targets(&[targets::LAND]),
    ],
    ..oracle::RISHADAN_PORT
};
