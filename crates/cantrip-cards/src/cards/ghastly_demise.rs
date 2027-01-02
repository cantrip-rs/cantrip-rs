use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature if its toughness is less than or equal to the number of cards in your graveyard."
/// (CR 608.2b, 608.2h): both numbers are read as the spell resolves; nothing happens if the target is no longer legal.
fn destroy_if_small(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let cards = g.state().graveyard_cards(item.controller).count() as i32;
    if g.chars(creature).toughness.unwrap_or(0) <= cards {
        destroy_target(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], destroy_if_small),
    ..oracle::GHASTLY_DEMISE
};
