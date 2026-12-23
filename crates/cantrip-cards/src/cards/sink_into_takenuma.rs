use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, sweep, targets};
use cantrip_oracle as oracle;

/// "Sweep — Return any number of Swamps you control to their owner's hand." (CR 608.2d), then "Target player discards a card for
/// each Swamp returned this way." (CR 701.9a): the player is the spell's target, and discards the number really returned, nothing
/// if zero or if they are no longer a legal target as the spell resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let swamp = g.words(item.object).subtype(Subtype::Swamp);
    let returned = sweep::return_any_number_of_lands_you_control(g, item, swamp, "Swamp")?;
    if let Some(player) = targets::player(g, item, 0) {
        discard_chosen(g, player, item.object, returned)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::SINK_INTO_TAKENUMA };
