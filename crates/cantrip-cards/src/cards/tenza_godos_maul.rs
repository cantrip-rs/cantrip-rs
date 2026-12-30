use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_is_legendary, attached_creature_of_color, attached_object, equip};
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1. As long as it's legendary, it gets an additional +2/+2. As long as it's red, it has trample."
/// (CR 613.4c, 613.1f): what the creature is now, the color word read through this card's words (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
        static_ability(Layer::PtModify, attached_creature_is_legendary, plus_pt::<2, 2>, "As long as it's legendary, it gets an additional +2/+2."),
        static_ability(Layer::Ability, attached_creature_of_color::<{ Color::Red as u8 }>, have_trample, "As long as it's red, it has trample."),
    ],
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    ..oracle::TENZA_GODOS_MAUL
};
