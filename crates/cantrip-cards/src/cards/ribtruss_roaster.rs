use cantrip_api::*;
use cantrip_mechanics::{devour, tokens, triggers};
use cantrip_oracle as oracle;

/// "Devour 1" (CR 702.82a) and "At the beginning of your end step, create a number of 1/1 black and green Pest creature tokens
/// equal to the number of +1/+1 counters on this creature." The count is the source's counters as they last existed on the
/// battlefield (its ruling, 2026-03-20), which `state().obj` keeps when the source has left.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<1>),
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_pests_for_counters_on_this,
        "At the beginning of your end step, create a number of 1/1 black and green Pest creature tokens equal to the number of +1/+1 counters on this creature. They have \"When this token dies, you gain 1 life.\"",
    )],
    ..oracle::RIBTRUSS_ROASTER
};

fn create_pests_for_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.state().obj(item.object).counters(CounterKind::PlusOne).max(0) as u32;
    tokens::create(g, item.controller, &tokens::PEST, n)?;
    Ok(())
}
