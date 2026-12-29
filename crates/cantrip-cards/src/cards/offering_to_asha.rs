use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {4}. You gain 4 life." (CR 118.12a, 701.6a, 119.3): the life is gained whether or not
/// the spell is countered (the ruling); with its one target gone the spell doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target_unless_pays::<4>(g, item)?;
    g.end_sentence();
    effects::gain_life(g, item, 4)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::OFFERING_TO_ASHA };
