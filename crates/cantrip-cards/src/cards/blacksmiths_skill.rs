use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Target permanent gains hexproof and indestructible until end of turn. If it's an artifact creature, it gets +2/+2 until end of
/// turn." (CR 611.2a, 702.11b, 702.12b): what the permanent is is read as the second sentence is followed (CR 608.2c), so an artifact
/// that becomes a creature later in the turn gets nothing.
fn protect_then_pump_an_artifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_gains_hexproof_and_indestructible_until_end_of_turn(g, item)?;
    g.end_sentence();
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let chars = g.chars(permanent);
    if chars.is(CardType::Artifact) && chars.is(CardType::Creature) {
        pump(g, item.object, permanent, 2, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PERMANENT], protect_then_pump_an_artifact_creature), ..oracle::BLACKSMITHS_SKILL };
