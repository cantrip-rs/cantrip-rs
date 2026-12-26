use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{all_creature_types, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[
        static_ability(Layer::Type, attached_object, all_creature_types, "Equipped creature gets +3/+0 and is every creature type."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 0>, "Equipped creature gets +3/+0 and is every creature type.").continues(),
    ],
    ..oracle::AMORPHOUS_AXE
};
