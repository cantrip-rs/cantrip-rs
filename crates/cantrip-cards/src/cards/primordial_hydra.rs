use cantrip_api::*;
use cantrip_mechanics::{double, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Double the number of +1/+1 counters on this creature" (CR 701.10e): as many more are put on it, and only while it is still
/// the permanent that triggered (CR 400.7).
fn double_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::permanent(g, item.object) {
        double::counters(g, &[item.object], CounterKind::PlusOne);
    }
    Ok(())
}

/// "As long as it has ten or more +1/+1 counters on it" (CR 604.1): the counters alone, not power or toughness.
fn itself_with_ten_plus_one_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).counters(CounterKind::PlusOne) >= 10
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with X +1/+1 counters on it." (CR 614.1c, 107.3m)
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(triggers::YOUR_UPKEEP, double_counters, "At the beginning of your upkeep, double the number of +1/+1 counters on this creature.")],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_ten_plus_one_counters,
        statics::have_trample,
        "This creature has trample as long as it has ten or more +1/+1 counters on it.",
    )],
    ..oracle::PRIMORDIAL_HYDRA
};
