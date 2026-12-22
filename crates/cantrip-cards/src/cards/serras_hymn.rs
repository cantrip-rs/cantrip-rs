use cantrip_api::*;
use cantrip_mechanics::{counters, effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "Prevent the next X damage that would be dealt this turn to any number of targets, divided as you choose" (CR 615.7, 601.2d):
/// a shield for each target still legal, of the share announced for it.
fn shield_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for slot in 0..item.target_count as usize {
            let share = g.state().share(item, slot);
            prevention::next_damage_to_target(g, item, slot, 0, share);
        }
    });
    Ok(())
}

/// The verse counters there as the ability is activated (its ruling; CR 601.2d), before the enchantment is sacrificed.
fn verses(q: &dyn Query, asker: &Asker, _: u32) -> u32 {
    counters::on_this::<{ CounterKind::Verse as usize }>(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Verse as usize }>,
            "At the beginning of your upkeep, you may put a verse counter on this enchantment.",
        ),
        ability(
            SACRIFICE_THIS,
            shield_each,
            "Sacrifice this enchantment: Prevent the next X damage that would be dealt this turn to any number of targets, divided as you choose, where X is the number of verse counters on this enchantment.",
        )
        .targets(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)])
        .divide(Divide { total: TargetSpec::COUNTED, reads: Some(verses) }),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next X damage that would be dealt this turn to any number of targets, divided as you choose, where X is the number of verse counters on this enchantment.")],
    ..oracle::SERRAS_HYMN
};
