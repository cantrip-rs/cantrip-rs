use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::colored_creatures_you_control::<{ Color::Green as u8 }>,
        statics::plus_pt::<0, 2>,
        "Green creatures you control get +0/+2.",
    )],
    ..oracle::JACQUES_LE_VERT
};
