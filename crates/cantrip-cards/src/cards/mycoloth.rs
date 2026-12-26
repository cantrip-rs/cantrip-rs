use cantrip_api::*;
use cantrip_mechanics::{devour, tokens, triggers};
use cantrip_oracle as oracle;

/// "Devour 2" (CR 702.82a) and "At the beginning of your upkeep, create a 1/1 green Saproling creature token for each +1/+1
/// counter on this creature." The count is the +1/+1 counters, not the creatures devoured (its ruling, 2008-10-01).
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<2>),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        create_saprolings_for_counters_on_this,
        "At the beginning of your upkeep, create a 1/1 green Saproling creature token for each +1/+1 counter on this creature.",
    )],
    ..oracle::MYCOLOTH
};

fn create_saprolings_for_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.state().obj(item.object).counters(CounterKind::PlusOne).max(0) as u32;
    tokens::create(g, item.controller, &tokens::SAPROLING, n)?;
    Ok(())
}
