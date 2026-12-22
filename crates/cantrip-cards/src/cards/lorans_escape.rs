use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact or creature gains hexproof and indestructible until end of turn. Scry 1." The keywords are a layer 6 effect
/// for the rest of the turn (CR 611.2a, 702.11b, 702.12b), then the scry happens (CR 701.22a). With its target gone the spell
/// does nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_gains_hexproof_and_indestructible_until_end_of_turn(g, item)?;
    effects::scry(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT_OR_CREATURE], effect), ..oracle::LORANS_ESCAPE };
