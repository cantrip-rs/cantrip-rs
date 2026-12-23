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

/// "Exile any number of target creatures that have -1/-1 counters on them": one that has lost its counters is an illegal target
/// (CR 608.2b, the ruling).
pub static DUST: CardDef = CardDef { spell: spell(&[targets::CREATURE_WITH_A_MINUS_ONE_COUNTER.between(0, TargetSpec::ANY_NUMBER)], effects::exile_targets), ..oracle::DUST };

pub static CARD: CardDef = CardDef { split: Some((&GRIND, &DUST)), ..oracle::GRIND_DUST };

pub static EXTRA: &[&CardDef] = &[&GRIND, &DUST];
