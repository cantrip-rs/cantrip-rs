use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -1/-1 until end of turn. If it's a Cyclops, destroy it." (CR 611.2a, 701.8a, 608.2b): the Cyclops test is
/// made as the spell resolves, after the -1/-1, and the creature is still the one chosen; with the target illegal nothing is done.
fn target_creature_gets_minus_one_and_destroys_it_if_cyclops(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_gets::<-1, -1>(g, item)?;
    g.end_sentence();
    let cyclops = g.words(item.object).subtype(Subtype::Cyclops);
    if g.chars(creature).has_subtype(cyclops) {
        g.destroy(creature);
    }
    Ok(())
}

/// "Target creature gets -1/-1 until end of turn. If it's a Cyclops, destroy it."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_creature_gets_minus_one_and_destroys_it_if_cyclops),
    ..oracle::EYE_GOUGE
};
