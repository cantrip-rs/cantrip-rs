use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell, then proliferate." (CR 701.6a, 701.34a): one sentence, so the counter and the proliferate are two
/// instructions in order. With its only target gone the spell does nothing at all (CR 608.2b), so nothing proliferates.
fn counter_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_then_proliferate),
    ..oracle::FUEL_FOR_THE_CAUSE
};
