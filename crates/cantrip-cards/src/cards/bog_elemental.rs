use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::protection;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
    ],
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::sacrifice_this_unless_you_sacrifice_a_land,
            "At the beginning of your upkeep, sacrifice this creature unless you sacrifice a land.",
        ),
    ],
    ..oracle::BOG_ELEMENTAL
};
