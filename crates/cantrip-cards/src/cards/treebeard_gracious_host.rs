use cantrip_api::*;
use cantrip_mechanics::targets::permanent_of_any_subtype;
use cantrip_mechanics::triggers::{ward, THIS_ENTERS, YOU_GAIN_LIFE};
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Target Halfling or Treefolk" (CR 115.1, 205.3m): a permanent under any player's control with either creature type.
fn halfling_or_treefolk(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    permanent_of_any_subtype(q, asker, t, &[Subtype::Halfling, Subtype::Treefolk])
}

/// "Put that many +1/+1 counters on target Halfling or Treefolk" (CR 119.9, 122.1): as many as the life gained in the event that
/// triggered it (`data[0]`).
fn that_many_counters_on_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, item.data[0] as i32);
    Ok(())
}

/// "Create two Food tokens" (CR 111.1, 111.10b): made together, as one event.
fn two_foods(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FOOD, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2}"),
        triggered(
            THIS_ENTERS,
            two_foods,
            "When Treebeard enters, create two Food tokens.",
        ),
        triggered(
            YOU_GAIN_LIFE,
            that_many_counters_on_the_target,
            "Whenever you gain life, put that many +1/+1 counters on target Halfling or Treefolk.",
        )
        .targets(&[target(halfling_or_treefolk)]),
    ],
    ..oracle::TREEBEARD_GRACIOUS_HOST
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
