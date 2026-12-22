use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Target creature you control gets +1/+1 and gains hexproof until end of turn. The Ring tempts you." (CR 611.2a, 702.11, 701.54).
/// A spell whose only target has become illegal does not resolve at all (CR 608.2b), so the Ring does not tempt you then.
fn pump_and_hexproof_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_hexproof::<1, 1>(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], pump_and_hexproof_then_the_ring_tempts_you),
    ..oracle::BOMBADILS_SONG
};
