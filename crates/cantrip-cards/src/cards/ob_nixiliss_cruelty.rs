use cantrip_api::*;
use cantrip_mechanics::replacements::{EXILE_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -5/-5 until end of turn. If that creature would die this turn, exile it instead." (CR 611.2c, 614.1a): the
/// replacement is made before state-based actions are checked, so it covers the death that -5/-5 causes too (CR 704.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_gets::<-5, -5>(g, item)?;
    g.end_sentence();
    exile_if_it_would_die(g, item, 0, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If that creature would die this turn, exile it instead.")],
    ..oracle::OB_NIXILISS_CRUELTY
};
