use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return X target cards from your graveyard to your hand. Exile Wildest Dreams." (CR 608.2c): exiled by its own
/// instruction, so a spell countered, or whose targets are all illegal (CR 608.2b), goes to the graveyard instead. With X 0
/// there is nothing to be illegal: it resolves and is exiled.
fn return_them_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    g.end_sentence();
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_YOUR_GRAVEYARD.counted()], return_them_and_exile_this),
    ..oracle::WILDEST_DREAMS
};
