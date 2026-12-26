use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}"), effects::this_gains_haste, "{B}: Skithiryx gains haste until end of turn."),
        ability(cost("{B}{B}"), regenerate::this_effect, "{B}{B}: Regenerate Skithiryx."),
    ],
    ..oracle::SKITHIRYX_THE_BLIGHT_DRAGON
};
