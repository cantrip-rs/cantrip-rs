use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature, then proliferate." (CR 701.34a): the proliferate happens after the destroy, so the destroyed creature is no
/// longer a candidate; choosing none is legal. A destroyed creature with a counter is not a permanent to choose once it has left.
fn destroy_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_then_proliferate),
    ..oracle::SPREAD_THE_SICKNESS
};
