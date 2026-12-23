use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +2/+2 and is goaded" (CR 701.15): the goader is this Aura's controller (CR 701.15b), read through
/// `attach::attached_to_it`.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when(EventMask::ATTACKS, triggers::equipped_creature_attacks),
        tokens::create_a_treasure,
        "Whenever enchanted creature attacks, you create a Treasure token.",
    )],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<2, 2>, "Enchanted creature gets +2/+2.")],
    goads: &[attach::attached_to_it],
    ..oracle::SHINY_IMPETUS
};
