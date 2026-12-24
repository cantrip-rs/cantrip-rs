use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with power less than or equal to the number of treasure counters on this enchantment" (CR 115.1): judged
/// as the ability is activated and again as it resolves (CR 608.2b). The sacrifice is a cost, so the counters are read as they
/// last were (CR 113.7a), and a creature that has no power counts as 0.
fn no_more_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && q.chars(id).power.unwrap_or(0) <= counters::on_this::<{ CounterKind::Treasure as usize }>(q, asker) as i32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Treasure as usize }>,
            "At the beginning of your upkeep, you may put a treasure counter on this enchantment.",
        ),
        ability(
            SACRIFICE_THIS,
            effects::gain_control_of_target,
            "Sacrifice this enchantment: Gain control of target creature with power less than or equal to the number of treasure counters on this enchantment. (This effect lasts indefinitely.)",
        )
        .targets(&[target(no_more_power)]),
    ],
    ..oracle::LEGACYS_ALLURE
};
