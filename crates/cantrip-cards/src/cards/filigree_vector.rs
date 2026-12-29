use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of any number of target creatures and a charge counter on each of any number of target
/// artifacts." (CR 115.3, 122.1, 608.2b): each target still legal gets its slot's counter, all of them put at once; an artifact
/// creature chosen in both slots gets both (the ruling).
fn counters_on_both_kinds_of_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let slots = g.state().spec_of(item).to_vec();
    let mut puts = Vec::new();
    for (index, &slot) in slots.iter().enumerate() {
        let Some(permanent) = targets::object(g, item, index) else { continue };
        let kind = if slot == 0 { CounterKind::PlusOne } else { CounterKind::Charge };
        puts.push((permanent, kind, 1));
    }
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            counters_on_both_kinds_of_target,
            "When this creature enters, put a +1/+1 counter on each of any number of target creatures and a charge counter on each of any number of target artifacts.",
        )
        .targets(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER), targets::ARTIFACT.between(0, TargetSpec::ANY_NUMBER)]),
        ability(
            cost("{1}").and(TAP).and(sacrifice(1, targets::filters::another_artifact)),
            effects::proliferate,
            "{1}, {T}, Sacrifice another artifact: Proliferate.",
        ),
    ],
    ..oracle::FILIGREE_VECTOR
};
