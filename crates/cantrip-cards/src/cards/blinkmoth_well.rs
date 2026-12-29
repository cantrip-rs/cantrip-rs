use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}").and(TAP), effects::tap_targets, "{2}, {T}: Tap target noncreature artifact.")
            .targets(&[targets::NONCREATURE_ARTIFACT]),
    ],
    ..oracle::BLINKMOTH_WELL
};
