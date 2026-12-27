use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. If it's an Ally, scry 2." The Ally check is made on the creature as the spell
/// resolves, read through the words of this card's text (CR 612), as Yip Yip does. Nothing happens if the target is gone.
fn pump_then_scry_two_if_ally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ally = g.words(item.object).subtype(Subtype::Ally);
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    pump(g, item.object, creature, 2, 2);
    g.end_sentence();
    if g.chars(creature).has_subtype(ally) {
        effects::scry_two(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_then_scry_two_if_ally),
    ..oracle::STAND_UNITED
};
