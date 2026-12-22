use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Destroy target creature. The Ring tempts you." (CR 701.8, 701.54): the Ring tempts you after the destruction, whether or
/// not the creature actually died (an indestructible one survives). If the target was illegal on resolution, the whole spell
/// does nothing and the Ring does not tempt you (CR 608.2b).
fn destroy_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], destroy_then_the_ring_tempts_you), ..oracle::CLAIM_THE_PRECIOUS };
