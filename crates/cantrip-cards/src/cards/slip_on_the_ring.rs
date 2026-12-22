use cantrip_api::*;
use cantrip_mechanics::{exile_and_return, targets, the_ring};
use cantrip_oracle as oracle;

/// "Exile target creature you own, then return it to the battlefield under your control. The Ring tempts you." (CR 400.7, 111.7,
/// 701.13, 701.54a): a creature you own returned under its owner's control is returned under yours, whoever controlled it. It comes
/// back as a new object; a token does not come back. The Ring tempts you either way, but not when the creature has become an
/// illegal target, as the spell does not resolve then (CR 608.2b).
fn exile_and_return_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        exile_and_return(g, &[creature])?;
    }
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_OWN], exile_and_return_then_the_ring_tempts_you), ..oracle::SLIP_ON_THE_RING };
