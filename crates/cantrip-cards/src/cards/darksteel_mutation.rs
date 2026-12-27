use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, creature_type_alone, have_indestructible};
use cantrip_mechanics::{attach::attached_object, lands, targets};
use cantrip_oracle as oracle;

// "Enchanted creature is an Insect artifact creature with base power and toughness 0/1 and has indestructible, and it loses all
// other abilities, card types, and creature types.": one ability and so one effect in layers 4, 6 and 7b, all at the time this
// Aura became attached (CR 613.6, 613.7e), so it goes on applying should the Aura lose its abilities in layer 6. Colors and
// supertypes are not named and stay.

/// "... is an Insect artifact creature ... and loses all other ... card types, and creature types" (CR 205.1a, 613.1d, layer 4):
/// its card types become artifact and creature alone, and its creature types Insect alone. Its other subtypes stay only where a
/// card type it still has corresponds to them: an artifact type (Equipment, Vehicle) stays, and the layers take those of the card
/// types it loses (a land type, Saga, a planeswalker type). Insect is a word of this card's rules text (CR 612.2).
fn insect_artifact_creature(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.types = TypeSet::of(&[CardType::Artifact, CardType::Creature]);
    creature_type_alone::<{ lands::sub(Subtype::Insect) }>(view, source, chars);
}

/// "... has indestructible, and it loses all other abilities" (CR 613.1f, layer 6): the loss, then indestructible, which is
/// therefore not lost with the rest.
fn only_indestructible(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.lose_all_abilities();
    have_indestructible(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Type, attached_object, insect_artifact_creature, "Enchanted creature is an Insect artifact creature."),
        StaticDef { apply: only_indestructible, ..loses_all_abilities(attached_object, "Enchanted creature loses all other abilities and has indestructible.") }
            .continues(),
        static_ability(Layer::PtSet, attached_object, base_pt::<0, 1>, "Enchanted creature has base power and toughness 0/1.").continues(),
    ],
    ..oracle::DARKSTEEL_MUTATION
};
