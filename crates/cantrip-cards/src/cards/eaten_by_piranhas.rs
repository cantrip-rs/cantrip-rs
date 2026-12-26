use cantrip_api::*;
use cantrip_mechanics::statics::{self, base_pt, creature_of_subtype_alone};
use cantrip_mechanics::{attach::attached_object, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Type, attached_object, creature_of_subtype_alone::<{ lands::sub(Subtype::Skeleton) }>, "Enchanted creature is a Skeleton creature."),
        static_ability(Layer::Color, attached_object, statics::is_black, "Enchanted creature is black.").continues(),
        loses_all_abilities(attached_object, "Enchanted creature loses all abilities.").continues(),
        static_ability(Layer::PtSet, attached_object, base_pt::<1, 1>, "Enchanted creature has base power and toughness 1/1.").continues(),
    ],
    ..oracle::EATEN_BY_PIRANHAS
};
