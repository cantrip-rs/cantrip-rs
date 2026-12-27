use cantrip_api::*;
use cantrip_mechanics::{attach, effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "... has flying and deathtouch" (CR 702.9, 702.2, layer 6).
fn have_flying_and_deathtouch(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(view, source, chars);
    statics::have_deathtouch(view, source, chars);
}

const TEXT: &str = "Enchanted creature is a black Dragon with base power and toughness 4/2, has flying and deathtouch, and is goaded.";

/// One static ability, its effects in layers 4, 5, 6 and 7b (CR 613.6): every creature type and color it had is overwritten,
/// its card types and supertypes stay (the ruling, 2025-06-06). Being goaded is no ability of the creature's (the ruling), so
/// it is the Aura's rule.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_DIES, effects::return_what_it_became_to_hand, "When Eye of Nidhogg is put into a graveyard from the battlefield, return it to its owner's hand.")],
    statics: &[
        static_ability(Layer::Type, attach::attached_object, statics::creature_type_alone::<{ lands::sub(Subtype::Dragon) }>, TEXT),
        static_ability(Layer::Color, attach::attached_object, statics::is_black, TEXT).continues(),
        static_ability(Layer::Ability, attach::attached_object, have_flying_and_deathtouch, TEXT).continues(),
        static_ability(Layer::PtSet, attach::attached_object, statics::base_pt::<4, 2>, TEXT).continues(),
    ],
    goads: &[attach::attached_to_it],
    ..oracle::EYE_OF_NIDHOGG
};
