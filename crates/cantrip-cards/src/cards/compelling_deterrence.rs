use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand. Then that player discards a card if you control a Zombie." (CR 400.3, 701.9a):
/// "that player" is the owner the permanent went to. The Zombie is looked for once the permanent has gone (CR 608.2c), so a Zombie
/// that was itself returned does not count (the ruling), and it is any permanent with that subtype, read through the spell's words
/// (CR 612.2).
fn return_it_then_its_owner_discards_if_you_control_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    g.return_to_hand(&[permanent]);
    g.end_sentence();
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    if g.permanents_of(item.controller).into_iter().any(|id| g.chars(id).has_subtype(zombie)) {
        discard_chosen(g, owner, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], return_it_then_its_owner_discards_if_you_control_a_zombie),
    ..oracle::COMPELLING_DETERRENCE
};
