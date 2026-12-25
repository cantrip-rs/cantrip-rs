use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, double the number of growth counters on this enchantment. Then create a 0/0 green and blue
/// Fractal creature token. Put X +1/+1 counters on it, where X is the number of growth counters on this enchantment." (CR 122.1,
/// 701.10e, 608.2c): X is the count after the doubling, or the count it left with if this enchantment has left the battlefield, where
/// nothing is doubled (CR 608.2h).
fn double_and_make_a_fractal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let growth = g.obj(item.object).counters(CounterKind::Growth);
    g.add_counters(item.object, CounterKind::Growth, growth);
    g.end_sentence();
    let x = g.obj(item.object).counters(CounterKind::Growth);
    tokens::create_with_counters(g, item.controller, &tokens::FRACTAL, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Growth as usize }>),
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        double_and_make_a_fractal,
        "At the beginning of your end step, double the number of growth counters on this enchantment. Then create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of growth counters on this enchantment.",
    )],
    ..oracle::PARADOX_ZONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
