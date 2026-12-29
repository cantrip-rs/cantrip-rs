use cantrip_api::*;
use cantrip_mechanics::attach::{equip, equip_quality};
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The equipped creature, the trigger's subject, is the source of the damage, with its power as this resolves (CR 120.3, 608.2h).
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS_SUBJECT,
            effects::that_creature_deals_damage_equal_to_its_power_to_first_target,
            "Whenever equipped creature attacks, it deals damage equal to its power to target creature defending player controls.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
        equip_quality(mana("{2}"), &[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>)], "Equip Elf {2}"),
        equip(mana("{5}"), "Equip {5}"),
    ],
    ..oracle::LOTHL_RIEN_BLADE
};
