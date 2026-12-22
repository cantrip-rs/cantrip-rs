use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<-3, -3>,
        "Enchanted creature gets -3/-3.",
    )],
    enchant: Some(targets::CREATURE),
    ..oracle::MIRES_GRASP
};
