use cantrip_api::*;
use cantrip_mechanics::{flurry, tokens};
use cantrip_oracle as oracle;

/// Flurry: "put a rally counter on this enchantment. Then create a 1/1 white Monk creature token with prowess for each rally
/// counter on it" (CR 603.2, 122.1). The count is read after the counter is put, as the ability resolves.
fn rally_then_a_monk_for_each_rally_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Rally, 1);
    g.end_sentence();
    let rally = g.obj(item.object).counters(CounterKind::Rally);
    tokens::create(g, item.controller, &tokens::MONK, rally as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[flurry::trigger(
        "Flurry \u{2014} Whenever you cast your second spell each turn, put a rally counter on this enchantment. Then create a 1/1 white Monk creature token with prowess for each rally counter on it.",
        rally_then_a_monk_for_each_rally_counter,
    )],
    ..oracle::ALIGNED_HEART
};

pub static EXTRA: &[&CardDef] = &[&tokens::MONK];
