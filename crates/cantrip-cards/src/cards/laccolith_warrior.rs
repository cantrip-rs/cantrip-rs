use cantrip_api::*;
use cantrip_mechanics::{combat, rampage, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
            combat::may_deal_its_power_to_target_creature_then_assign_no_combat_damage,
            "Whenever this creature becomes blocked, you may have it deal damage equal to its power to target creature. If you do, this creature assigns no combat damage this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::LACCOLITH_WARRIOR
};
