use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put a shred counter on this creature. Then mill a card for each shred counter on this
/// creature." (CR 603.2, 122.1, 701.17a): the count is read after the counter goes on, so the first upkeep mills one card.
fn shred_then_mill_for_each_shred(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_self::<{ CounterKind::Shred as usize }, 1>(g, item)?;
    g.end_sentence();
    let shreds = g.obj(item.object).counters(CounterKind::Shred).max(0) as u32;
    g.mill(item.controller, shreds);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::STEP_BEGAN, triggers::your_upkeep),
        shred_then_mill_for_each_shred,
        "At the beginning of your upkeep, put a shred counter on this creature. Then mill a card for each shred counter on this creature.",
    )],
    ..oracle::CEPHALID_VANDAL
};
