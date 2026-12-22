use cantrip_api::*;
use cantrip_mechanics::{discover, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ATTACK_A_PLAYER,
            effects::charge_counters_on_self::<1>,
            "Whenever you attack a player, put a charge counter on this artifact.",
        ),
        ability(
            cost("{1}").and(remove_counters(CounterKind::Charge, 2)),
            discover::discover_n::<4>,
            "{1}, Remove two charge counters from this artifact: Discover 4. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::LONG_RANGE_SENSOR
};
