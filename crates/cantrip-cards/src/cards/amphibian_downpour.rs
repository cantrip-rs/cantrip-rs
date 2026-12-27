use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, creature_of_subtype_alone};
use cantrip_mechanics::{attach::attached_object, lands, storm, targets};
use cantrip_oracle as oracle;

// "Enchanted creature loses all abilities and is a blue Frog creature with base power and toughness 1/1.": one static
// ability, an effect in each of layers 4, 5, 6 and 7b, all at the time this Aura became attached (CR 613.6, 613.7e).

/// "... is a blue ..." (CR 105.3, layer 5): blue and no other color. Blue is a word of this card's rules text (CR 612).
fn blue(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.colors = ColorSet::of(view.words(source).color(Color::Blue));
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies. Copies become tokens.)")],
    statics: &[
        static_ability(Layer::Type, attached_object, creature_of_subtype_alone::<{ lands::sub(Subtype::Frog) }>, "Enchanted creature is a Frog creature."),
        static_ability(Layer::Color, attached_object, blue, "Enchanted creature is blue.").continues(),
        loses_all_abilities(attached_object, "Enchanted creature loses all abilities.").continues(),
        static_ability(Layer::PtSet, attached_object, base_pt::<1, 1>, "Enchanted creature has base power and toughness 1/1.").continues(),
    ],
    ..oracle::AMPHIBIAN_DOWNPOUR
};
