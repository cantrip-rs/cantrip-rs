use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target instant or sorcery card from your graveyard to your hand. Exile Flood of Recollection." With its only target
/// illegal the spell does nothing (CR 608.2b), so it is not exiled then and goes to the graveyard.
fn return_then_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD], return_then_exile_this),
    ..oracle::FLOOD_OF_RECOLLECTION
};
