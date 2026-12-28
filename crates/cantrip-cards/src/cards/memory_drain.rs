use cantrip_api::*;
use cantrip_mechanics::{counter_target, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Scry 2." The counter comes first, then the scry, two instructions with an end of sentence between
/// them (CR 608.2c). With its one target gone the spell does not resolve (CR 608.2b), so there is no scry either.
fn counter_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target(g, item, 0);
    g.end_sentence();
    effects::scry(g, item, 2)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_then_scry), ..oracle::MEMORY_DRAIN };
