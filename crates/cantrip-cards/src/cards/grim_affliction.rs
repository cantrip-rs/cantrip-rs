use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on target creature, then proliferate." (CR 122.1a, 701.34a, 608.2c): the counter goes on the spell's
/// target, then proliferate chooses any number of permanents and players with a counter, the new -1/-1 counter included.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::minus_one_counters_on_target::<1>(g, item)?;
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::GRIM_AFFLICTION };
