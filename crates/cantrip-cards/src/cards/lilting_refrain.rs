use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_x, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {X}, where X is the number of verse counters on this enchantment" (CR 118.12a,
/// 608.2h): the counters it had as it last existed; the payment is asked even for {0} (CR 118.5).
fn counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let verses = g.obj(item.object).counters(CounterKind::Verse) as u32;
    counter_unless_pays_x(g, item, 0, verses)?;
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
            SACRIFICE_THIS,
            counter,
            "Sacrifice this enchantment: Counter target spell unless its controller pays {X}, where X is the number of verse counters on this enchantment.",
        )
        .targets(&[targets::SPELL]),
    ],
    ..oracle::LILTING_REFRAIN
};
