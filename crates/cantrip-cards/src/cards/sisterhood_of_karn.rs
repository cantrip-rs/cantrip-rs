use cantrip_api::*;
use cantrip_mechanics::{double, effects, triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND};
use cantrip_oracle as oracle;

/// "Paradox — Whenever you cast a spell from anywhere other than your hand, double the number of +1/+1 counters on this
/// creature" (CR 603.2, 122.1): the count is read as the ability resolves.
fn paradox(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    double::counters(g, &[item.object], CounterKind::PlusOne);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
        paradox,
        "Paradox \u{2014} Whenever you cast a spell from anywhere other than your hand, double the number of +1/+1 counters on this creature.",
    )],
    ..oracle::SISTERHOOD_OF_KARN
};
