use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_is_legendary, attached_object, equip};
use cantrip_mechanics::statics::{have_menace, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 0>, "Equipped creature gets +3/+0."),
        static_ability(
            Layer::Ability,
            attached_creature_is_legendary,
            have_menace,
            "As long as equipped creature is legendary, it has menace.",
        ),
    ],
    ..oracle::GIMLIS_AXE
};
