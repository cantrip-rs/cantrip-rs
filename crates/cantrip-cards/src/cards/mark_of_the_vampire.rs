use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::{have_lifelink, plus_pt}, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +2/+2 and has lifelink" is one sentence in two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, have_lifelink, "Enchanted creature gets +2/+2 and has lifelink."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Enchanted creature gets +2/+2 and has lifelink.").continues(),
    ],
    ..oracle::MARK_OF_THE_VAMPIRE
};
