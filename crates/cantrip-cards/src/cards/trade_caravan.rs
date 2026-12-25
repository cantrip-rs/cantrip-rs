use cantrip_api::*;
use cantrip_mechanics::{an_opponents_upkeep, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::counters_on_self::<{ CounterKind::Currency as usize }, 1>,
            "At the beginning of your upkeep, put a currency counter on this creature.",
        ),
        ability(
            remove_counters(CounterKind::Currency, 2),
            effects::untap_targets,
            "Remove two currency counters from this creature: Untap target basic land. Activate only during an opponent's upkeep.",
        )
        .targets(&[targets::BASIC_LAND])
        .condition(an_opponents_upkeep),
    ],
    ..oracle::TRADE_CARAVAN
};
