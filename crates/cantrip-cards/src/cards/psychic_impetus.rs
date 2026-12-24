use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +2/+2 and is goaded" (CR 701.15): the goader is this Aura's controller (CR 701.15b), read through
/// `attach::attached_to_it`.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(when(EventMask::ATTACKS, triggers::equipped_creature_attacks), effects::scry_two, "Whenever enchanted creature attacks, you scry 2.")],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<2, 2>, "Enchanted creature gets +2/+2.")],
    goads: &[attach::attached_to_it],
    ..oracle::PSYCHIC_IMPETUS
};
