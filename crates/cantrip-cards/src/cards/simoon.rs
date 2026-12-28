use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Simoon deals 1 damage to each creature target opponent controls" (CR 120.3): the creatures that opponent controls as the spell
/// resolves (CR 608.2h). With its one target illegal the spell doesn't resolve (CR 608.2b).
fn simoon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    effects::damage_each_creature_where(g, item, 1, |g, id| g.controller(id) == opponent);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], simoon),
    ..oracle::SIMOON
};
