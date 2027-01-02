use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{have_reach, plus_pt};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::ENCHANTED_CREATURE_DEALT_DAMAGE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever equipped creature is dealt damage, it deals damage equal to its power to target player or planeswalker." (CR 120.3,
        // 608.2h): the equipped creature is the subject and the source, and its power is read as the ability resolves.
        triggered(
            ENCHANTED_CREATURE_DEALT_DAMAGE,
            effects::that_creature_deals_damage_equal_to_its_power_to_first_target,
            "Whenever equipped creature is dealt damage, it deals damage equal to its power to target player or planeswalker.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
        equip(mana("{2}{R}"), "Equip {2}{R}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_reach, "Equipped creature gets +2/+0 and has reach."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0 and has reach.").continues(),
    ],
    ..oracle::FIENDLASH
};
