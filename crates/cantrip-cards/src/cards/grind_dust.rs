use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on each of up to two target creatures." (CR 122.1, 601.2c, 608.2b): on every target still legal, put on
/// together.
fn grind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    effects::counters_on_each(g, &creatures, CounterKind::MinusOne, 1);
    Ok(())
}

pub static GRIND: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], grind), ..oracle::GRIND };

/// "Target creatures that have -1/-1 counters on them": one that has lost its counters is an illegal target (CR 608.2b, the
/// ruling).
fn creature_with_a_minus_one_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).counters(CounterKind::MinusOne) > 0)
}

/// "Exile any number of target creatures that have -1/-1 counters on them." (CR 701.13a, 608.2b): those still legal, together.
fn dust(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile_all(&targets::legal_objects(g, item));
    Ok(())
}

pub static DUST: CardDef = CardDef { spell: spell(&[up_to(TargetSpec::ANY_NUMBER, creature_with_a_minus_one_counter)], dust), ..oracle::DUST };

pub static CARD: CardDef = CardDef { split: Some((&GRIND, &DUST)), ..oracle::GRIND_DUST };

pub static EXTRA: &[&CardDef] = &[&GRIND, &DUST];
