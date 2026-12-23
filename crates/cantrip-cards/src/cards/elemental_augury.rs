use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// Look at and reorder the targeted player's top three cards (CR 608.2b, 608.2c).
fn look_and_reorder(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    library::look_at_top_put_back_in_any_order(g, item.controller, player, item.object, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}"),
        look_and_reorder,
        "{3}: Look at the top three cards of target player's library, then put them back in any order.",
    ).targets(&[targets::PLAYER])],
    ..oracle::ELEMENTAL_AUGURY
};
