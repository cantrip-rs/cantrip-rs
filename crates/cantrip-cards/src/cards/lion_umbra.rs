use cantrip_api::*;
use cantrip_mechanics::{attach, modified, statics, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(modified::MODIFIED_CREATURE),
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_reach_and_vigilance, "Enchanted creature gets +3/+3 and has reach and vigilance."),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<3, 3>, "Enchanted creature gets +3/+3 and has reach and vigilance.").continues(),
    ],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::LION_UMBRA
};
