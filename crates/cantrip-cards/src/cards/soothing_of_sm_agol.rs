use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Return target nontoken creature to its owner's hand. The Ring tempts you." (CR 608.2b, 701.54a): your own creature returned this
/// way is gone before the Ring-bearer is chosen.
fn return_it_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONTOKEN_CREATURE], return_it_then_the_ring_tempts_you), ..oracle::SOOTHING_OF_SM_AGOL };
