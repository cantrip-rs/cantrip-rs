use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Add {R}{R}": the effect of a triggered ability, which uses the stack (it is not a mana ability, CR 605.1b).
fn add_rr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CAST_YOUR_FIRST_SPELL, add_rr, "Whenever you cast your first spell each turn, add {R}{R}.")],
    ..oracle::RODEO_PYROMANCERS
};
