use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, domain, targets};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Target player discards a card for each basic land type among lands you control." (CR 701.9a, 305.6): the count is
/// of the spell's controller's lands, made as the spell resolves; the target chooses the cards from its hand.
fn discard_by_domain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        let types = domain::count(g, item.controller) as u32;
        discard_chosen(g, player, item.object, types)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], discard_by_domain), ..oracle::VOICES_FROM_THE_VOID };
