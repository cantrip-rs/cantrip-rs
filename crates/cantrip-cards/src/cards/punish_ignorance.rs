use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Its controller loses 3 life and you gain 3 life." (CR 701.6a, 119.3): its controller is the one it had on the
/// stack (CR 608.2h), and both halves happen also when the spell can't be countered (the ruling); with its one target gone the
/// spell doesn't resolve (CR 608.2b).
fn counter_and_drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target_then_its_controller_loses_life::<3>(g, item)?;
    effects::gain_life(g, item, 3)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_and_drain), ..oracle::PUNISH_IGNORANCE };
