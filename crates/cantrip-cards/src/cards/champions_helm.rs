use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_is_legendary, attached_object, equip};
use cantrip_mechanics::statics::{have_hexproof, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2."),
        static_ability(
            Layer::Ability,
            attached_creature_is_legendary,
            have_hexproof,
            "As long as equipped creature is legendary, it has hexproof.",
        ),
    ],
    ..oracle::CHAMPIONS_HELM
};
