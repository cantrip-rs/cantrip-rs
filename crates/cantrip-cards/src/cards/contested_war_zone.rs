use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU,
            effects::subjects_controller_gains_control_of_this,
            "Whenever a creature deals combat damage to you, that creature's controller gains control of this land.",
        ),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}").and(TAP),
            effects::attacking_creatures_get_until_end_of_turn::<1, 0>,
            "{1}, {T}: Attacking creatures get +1/+0 until end of turn.",
        ),
    ],
    ..oracle::CONTESTED_WAR_ZONE
};
