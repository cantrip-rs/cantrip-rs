use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "It deals X damage to any target, where X is the number of verse counters on this enchantment" (CR 120.1, 608.2h): the counters
/// it had as it last existed.
fn burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let verses = g.obj(item.object).counters(CounterKind::Verse) as u32;
    damage_target(g, item, 0, verses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Verse as usize }>,
            "At the beginning of your upkeep, you may put a verse counter on this enchantment.",
        ),
        ability(
            cost("{2}{R}").and(SACRIFICE_THIS),
            burn,
            "{2}{R}, Sacrifice this enchantment: It deals X damage to any target, where X is the number of verse counters on this enchantment.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::TORCH_SONG
};
