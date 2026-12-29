use cantrip_api::*;
use cantrip_mechanics::{double, effects, triggers};
use cantrip_oracle as oracle;

/// "Double the number of +1/+1 counters on Lily Bowen if its power is 16 or less. Otherwise, remove all but one +1/+1 counter
/// from it, then you gain 1 life for each +1/+1 counter removed this way." (CR 608.2h, 701.10e): the power is read as this
/// resolves, and the doubling is putting that many more counters, which counter replacements apply to (the 2024-03-08 ruling).
/// A Lily Bowen no longer on the battlefield has no counters to double or remove.
fn double_or_prune(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lily = item.object;
    if !g.is_on_battlefield(lily) {
        return Ok(());
    }
    if g.chars(lily).power.unwrap_or(0) <= 16 {
        double::counters(g, &[lily], CounterKind::PlusOne);
    } else {
        let excess = (g.obj(lily).counters(CounterKind::PlusOne) - 1).max(0);
        let removed = g.remove_counters(lily, CounterKind::PlusOne, excess);
        g.gain_life(item.controller, removed);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        double_or_prune,
        "At the beginning of your upkeep, double the number of +1/+1 counters on Lily Bowen if its power is 16 or less. Otherwise, remove all but one +1/+1 counter from it, then you gain 1 life for each +1/+1 counter removed this way.",
    )],
    ..oracle::LILY_BOWEN_RAGING_GRANDMA
};
