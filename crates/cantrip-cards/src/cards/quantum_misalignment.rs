use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target creature you control, except it isn't legendary." The copy takes the creature's
/// copiable values as the spell resolves (CR 707.2) without the legendary supertype (CR 707.9b); nothing if the creature is no longer a
/// legal target (CR 608.2b).
fn token_copy_nonlegendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(creature).nonlegendary();
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], token_copy_nonlegendary),
    rebound: true,
    ..oracle::QUANTUM_MISALIGNMENT
};
