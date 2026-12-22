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
            cost("{W}").and(SACRIFICE_THIS),
            effects::destroy_each_target,
            "{W}, Sacrifice this enchantment: Destroy up to X target artifacts and/or enchantments, where X is the number of verse counters on this enchantment.",
        )
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT.between(0, TargetSpec::COUNTED)])
        .counted_by(counters::on_this::<{ CounterKind::Verse as usize }>),
    ],
    ..oracle::SERRAS_LITURGY
};
