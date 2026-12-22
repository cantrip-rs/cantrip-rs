use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)",
    ],
    statics: &[
        characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Molimo's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0),
    ],
    ..oracle::MOLIMO_MARO_SORCERER
};
