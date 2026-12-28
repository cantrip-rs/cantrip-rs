use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, creature_of_subtype_alone};
use cantrip_mechanics::{attach::attached_object, lands, targets};
use cantrip_oracle as oracle;

// "Enchanted creature loses all abilities and is a Coward creature with base power and toughness 0/1. (It keeps all supertypes
// but loses all other types and creature types.)": one static ability, an effect in each of layers 4, 6 and 7b, all at the time
// this Aura became attached (CR 613.6, 613.7e). Colors are not named and stay.

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Type, attached_object, creature_of_subtype_alone::<{ lands::sub(Subtype::Coward) }>, "Enchanted creature is a Coward creature."),
        loses_all_abilities(attached_object, "Enchanted creature loses all abilities.").continues(),
        static_ability(Layer::PtSet, attached_object, base_pt::<0, 1>, "Enchanted creature has base power and toughness 0/1.").continues(),
    ],
    ..oracle::REPROBATION
};
