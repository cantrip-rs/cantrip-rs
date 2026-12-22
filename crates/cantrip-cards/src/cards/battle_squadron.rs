use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    statics: &[
        characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_creatures_you_control,
        "Battle Squadron's power and toughness are each equal to the number of creatures you control.",
    )
    .lost_pt(0, 0),
    ],
    ..oracle::BATTLE_SQUADRON
};
