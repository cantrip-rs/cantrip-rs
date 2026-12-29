use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, may_attach_to_it};
use cantrip_mechanics::statics::{have_haste, plus_pt};
use cantrip_mechanics::{lands, triggers::creature_of_subtype_enters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_of_subtype_enters::<{ lands::sub(Subtype::Warrior) }>),
            may_attach_to_it,
            "Whenever a Warrior creature enters, you may attach this Equipment to it.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_haste, "Equipped creature gets +2/+1 and has haste."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1 and has haste.").continues(),
    ],
    ..oracle::OBSIDIAN_BATTLE_AXE
};
