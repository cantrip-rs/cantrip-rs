use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a lore counter on this enchantment, then draw a card for each lore counter on it" (CR 122.1, 603.2): the counter goes on
/// first, so the first upkeep draws one card and each later upkeep draws one more than the last.
fn lore_counter_then_draw_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Lore, 1);
    let counters = g.obj(item.object).counters(CounterKind::Lore).max(0) as u32;
    effects::draw(g, item, counters)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        lore_counter_then_draw_for_each,
        "At the beginning of your upkeep, put a lore counter on this enchantment, then draw a card for each lore counter on this enchantment.",
    )],
    ..oracle::MIND_UNBOUND
};
