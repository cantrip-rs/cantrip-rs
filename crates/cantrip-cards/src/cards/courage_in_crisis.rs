use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature, then proliferate." (CR 701.34a): the counter goes on first, so the creature it lands on is among
/// the permanents the proliferate may choose; choosing none is legal.
fn put_a_plus_one_counter_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counters_on_target::<1>(g, item)?;
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], put_a_plus_one_counter_then_proliferate),
    ..oracle::COURAGE_IN_CRISIS
};
