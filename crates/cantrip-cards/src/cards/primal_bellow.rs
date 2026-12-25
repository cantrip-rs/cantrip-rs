use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 until end of turn for each Forest you control." The Forests are counted once, as the spell resolves
/// (CR 608.2h, 611.2a), a Forest being any permanent with the subtype this card's text names (CR 205.3i, 612.2); nothing if the target
/// is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let forest = g.words(item.object).subtype(Subtype::Forest);
    let forests = permanents_with_subtype_you_control(g, item.controller, forest) as i32;
    pump(g, item.object, creature, forests, forests);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::PRIMAL_BELLOW };
