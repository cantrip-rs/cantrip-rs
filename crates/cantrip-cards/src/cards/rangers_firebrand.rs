use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Ranger's Firebrand deals 2 damage to any target. The Ring tempts you." (CR 120.3, 701.54a): two sentences, so the damage
/// is dealt first and the Ring-bearer is chosen after it (CR 608.2c). The one target is the whole spell's: if it is illegal as
/// the spell resolves, nothing happens, the Ring's temptation included (CR 608.2b).
fn deal_2_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<2>(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], deal_2_then_the_ring_tempts_you), ..oracle::RANGERS_FIREBRAND };
