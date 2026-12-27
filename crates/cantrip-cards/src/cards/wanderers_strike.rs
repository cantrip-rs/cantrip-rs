use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target creature, then proliferate." (CR 701.34a): the exiled creature leaves the battlefield first, so it is not a candidate
/// for the proliferate; choosing none is legal.
fn exile_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_then_proliferate),
    ..oracle::WANDERERS_STRIKE
};
