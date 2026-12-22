use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_you_control,
            statics::plus_pt::<0, 1>,
            "Other creatures you control get +0/+1.",
        ),
    ],
    ..oracle::VETERAN_ARMORER
};
