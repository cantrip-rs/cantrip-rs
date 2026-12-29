use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, attach::exile_enchanted_creature, statics::base_pt, targets};
use cantrip_oracle as oracle;

// "Enchanted creature loses all abilities and has base power and toughness 1/1": one static ability, an effect in layer 6
// and one in layer 7b, both at the time this Aura became attached (CR 613.6, 613.7e).

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        loses_all_abilities(attached_object, "Enchanted creature loses all abilities."),
        static_ability(Layer::PtSet, attached_object, base_pt::<1, 1>, "Enchanted creature has base power and toughness 1/1.").continues(),
    ],
    abilities: &[ability(cost("{2}{C}"), exile_enchanted_creature, "{2}{C}: Exile enchanted creature.")],
    ..oracle::UTTER_INSIGNIFICANCE
};
