use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. When you do, ..." (CR 603.12): the reflexive ability
/// triggers if the card moved, about the permanent it became; its own target is chosen as it goes on the stack (the rulings).
fn back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if g.obj(card).became.is_some() {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Object(returned));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], back),
    delayed: &[delayed_trigger(fight::that_creature_fights_first_target, "When you do, it fights up to one target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    ..oracle::BACK_FOR_MORE
};
