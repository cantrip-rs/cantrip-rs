use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target creature spell. Put two +1/+1 counters on up to one target creature." (CR 701.6a, 122.1): each target is judged on
/// its own as this resolves (CR 608.2b), so either half happens without the other, and the +1/+1 counters are put on also when
/// the spell can't be countered.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    if let Some(creature) = targets::object(g, item, 1) {
        g.add_counters(creature, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_SPELL, targets::CREATURE.optional()], effect),
    ..oracle::TRAP_ESSENCE
};
