use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1}. Scry 1." (CR 608.2b, 118.12): a target that is gone on resolution
/// makes the spell fizzle, so no scry happens either.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target_unless_pays::<1>(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::STYMIED_HOPES };
