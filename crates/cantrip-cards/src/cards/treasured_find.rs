use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target card from your graveyard to your hand. Exile Treasured Find." (CR 608.2c): exiled by its own instruction, so a
/// spell countered, or with an illegal target (CR 608.2b), goes to the graveyard instead.
fn return_target_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_YOUR_GRAVEYARD], return_target_and_exile_this),
    ..oracle::TREASURED_FIND
};
