use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap target creature and put three stun counters on it. Scry 1." The creature is tapped and gets its counters as this resolves
/// if it is still a legal target (CR 608.2b, 701.26a, 122.1d), then scry 1 (CR 701.22a). With its only target gone the spell
/// does not resolve at all, so no scry happens.
fn tap_stun_three_and_scry_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_stun::<3>(g, item)?;
    effects::scry(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], tap_stun_three_and_scry_one),
    ..oracle::IMPEDE_MOMENTUM
};
