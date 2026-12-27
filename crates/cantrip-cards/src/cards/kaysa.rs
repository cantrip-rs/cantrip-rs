use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::colored_creatures_you_control::<{ Color::Green as u8 }>,
        statics::plus_pt::<1, 1>,
        "Green creatures you control get +1/+1.",
    )],
    ..oracle::KAYSA
};
