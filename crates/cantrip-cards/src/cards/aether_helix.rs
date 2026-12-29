use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand. Return target permanent card from your graveyard to your hand." (CR 608.2b): each
/// target is judged on its own, so the second still returns when the first has become illegal.
fn return_first_then_second_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    let Some(card) = targets::object(g, item, 1) else { return Ok(()) };
    g.return_to_hand(&[card]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT, targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD], return_first_then_second_from_your_graveyard),
    ..oracle::AETHER_HELIX
};
