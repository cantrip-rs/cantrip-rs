use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, vanishing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<1>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            effects::counters_on_self::<{ CounterKind::Time as usize }, 1>,
            "Whenever a creature you control deals combat damage to a player, put a time counter on this creature.",
        ),
    ],
    ..oracle::LAVACORE_ELEMENTAL
};
