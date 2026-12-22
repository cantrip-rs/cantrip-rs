use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Verse as usize }>,
            "At the beginning of your upkeep, you may put a verse counter on this enchantment.",
        ),
        ability(
            cost("{U}").and(SACRIFICE_THIS),
            effects::return_each_target_to_hand,
            "{U}, Sacrifice this enchantment: Return up to X target permanents to their owners' hands, where X is the number of verse counters on this enchantment.",
        )
        .targets(&[targets::PERMANENT.between(0, TargetSpec::COUNTED)])
        .counted_by(counters::on_this::<{ CounterKind::Verse as usize }>),
    ],
    ..oracle::RECANTATION
};
