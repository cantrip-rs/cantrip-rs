use cantrip_api::*;
use cantrip_mechanics::{kicker, targets};
use cantrip_oracle as oracle;

/// "Counter target spell if it was kicked." (CR 702.33d): any spell can be the target, and whether it was kicked is asked only as
/// this resolves (the ruling); one that wasn't is not countered.
fn counter_if_kicked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if kicker::spell_was_kicked(g, spell) {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_if_kicked), ..oracle::ERTAIS_TRICKERY };
