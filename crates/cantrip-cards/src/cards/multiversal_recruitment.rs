use cantrip_api::*;
use cantrip_mechanics::{flashback, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target creature you control, except it isn't legendary" (CR 111.1, 707.2, 707.9b): what copies the token
/// isn't legendary either.
fn create_a_nonlegendary_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(target).nonlegendary();
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], create_a_nonlegendary_copy),
    ways: &[flashback::way(cost("{5}{U}{U}"), "Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::MULTIVERSAL_RECRUITMENT
};
