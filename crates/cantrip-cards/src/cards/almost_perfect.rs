use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::{base_pt, have_indestructible}, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, have_indestructible, "Enchanted creature has base power and toughness 9/10 and has indestructible."),
        static_ability(Layer::PtSet, attached_object, base_pt::<9, 10>, "Enchanted creature has base power and toughness 9/10 and has indestructible.").continues(),
    ],
    ..oracle::ALMOST_PERFECT
};
