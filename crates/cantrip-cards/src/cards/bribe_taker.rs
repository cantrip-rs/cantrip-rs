use cantrip_api::*;
use cantrip_mechanics::{choose, counters, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "For each kind of counter on permanents you control, you may put your choice of a +1/+1 counter or a counter of that kind on this
/// creature." (CR 122.1, 608.2d): once for each kind, however many counters of it there are (the ruling), a choice for each before the
/// counters are put on together. For +1/+1 counters the two choices are one.
fn take_bribes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !is_live(g, item.object) {
        return Ok(());
    }
    let mut taken: Vec<(ObjectId, CounterKind, i32)> = Vec::new();
    for kind in counters::kinds_on_permanents_of(&*g, item.controller) {
        let mut kinds = vec![CounterKind::PlusOne];
        if kind != CounterKind::PlusOne {
            kinds.push(kind);
        }
        let mut modes: Vec<Label> = kinds.iter().map(|&kind| Label::Counter(kind)).collect();
        modes.push(Label::Card(item.ability.card, 0));
        let chosen = choose::one_of(g, item.controller, item.object, modes)?;
        if let Some(&kind) = kinds.get(chosen as usize) {
            taken.push((item.object, kind, 1));
        }
    }
    g.add_counters_together(&taken);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["No counter"],
    abilities: &[triggered(
        THIS_ENTERS,
        take_bribes,
        "When this creature enters, for each kind of counter on permanents you control, you may put your choice of a +1/+1 counter or a counter of that kind on this creature.",
    )],
    ..oracle::BRIBE_TAKER
};
