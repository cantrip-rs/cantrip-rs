use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_of_color_you_control::<{ Color::Green as u8 }>,
        statics::have_intimidate,
        "Other green creatures you control have intimidate.",
    )],
    ..oracle::BELLOWING_TANGLEWURM
};
