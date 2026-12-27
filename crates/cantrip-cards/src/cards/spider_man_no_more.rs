use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, creature_type_alone, have_defender};
use cantrip_mechanics::{attach::attached_object, lands, targets};
use cantrip_oracle as oracle;

// "Enchanted creature is a Citizen with base power and toughness 1/1. It has defender and loses all other abilities.": one
// paragraph, so one static ability (CR 113.2c) and one effect in layers 4, 6 and 7b (CR 613.6), all at the time the Aura became
// attached (CR 613.7e).

/// "It has defender and loses all other abilities" (CR 613.1f, layer 6): the loss, then defender, which is therefore not lost with
/// the rest.
fn only_defender(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.lose_all_abilities();
    have_defender(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Type, attached_object, creature_type_alone::<{ lands::sub(Subtype::Citizen) }>, "Enchanted creature is a Citizen."),
        StaticDef { apply: only_defender, ..loses_all_abilities(attached_object, "Enchanted creature has defender and loses all other abilities.") }
            .continues(),
        static_ability(Layer::PtSet, attached_object, base_pt::<1, 1>, "Enchanted creature has base power and toughness 1/1.").continues(),
    ],
    ..oracle::SPIDER_MAN_NO_MORE
};
