use cantrip_api::*;
use cantrip_mechanics::{domain, targets};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Target player draws a card for each basic land type among lands they control." (CR 121.1, 305.6): the count is of the
/// target's lands, made as the spell resolves; nothing if the target is no longer a legal player (CR 608.2b).
fn draw_by_domain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        let types = domain::count(g, player) as u32;
        g.draw(player, types);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], draw_by_domain), ..oracle::ALLIED_STRATEGIES };
