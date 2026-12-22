use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gains indestructible until end of turn. Scry 1." The creature's keyword is a layer 6 effect for the rest of
/// the turn (CR 611.2a, 702.12b), then the scry happens (CR 701.22a). With its target gone the spell does nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gains_indestructible(g, item)?;
    effects::scry(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::SHELTERING_LIGHT };
