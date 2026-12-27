use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Target permanent gains hexproof and indestructible until end of turn. If it's an artifact creature, it gets +2/+2 until end of
/// turn." (CR 611.2a, 702.11b, 702.12b): what the permanent is is read as the second sentence is followed (CR 608.2c), so an artifact
/// that becomes a creature later in the turn gets nothing. The target is judged once, as the spell begins to resolve (CR 608.2b): the
/// hexproof it gains here doesn't make an opponent's creature an illegal target for the second sentence.
fn protect_then_pump_an_artifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_gains_hexproof_and_indestructible_until_end_of_turn(g, item)?;
    g.end_sentence();
    let chars = g.chars(permanent);
    if chars.is(CardType::Artifact) && chars.is(CardType::Creature) {
        pump(g, item.object, permanent, 2, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PERMANENT], protect_then_pump_an_artifact_creature), ..oracle::BLACKSMITHS_SKILL };
