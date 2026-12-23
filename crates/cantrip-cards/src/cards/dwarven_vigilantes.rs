use cantrip_api::*;
use cantrip_mechanics::{combat, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
            combat::may_deal_its_power_to_target_creature_then_assign_no_combat_damage,
            "Whenever this creature attacks and isn't blocked, you may have it deal damage equal to its power to target creature. If you do, this creature assigns no combat damage this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::DWARVEN_VIGILANTES
};
