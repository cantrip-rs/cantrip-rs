use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both —" (CR 700.2): each mode has its own target (CR 700.2c), which may be the same creature, and the modes are
/// carried out in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets::<1, 1>, "Target creature gets +1/+1 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::return_first_target_to_hand, "Return target creature to its owner's hand.").targets(&[targets::CREATURE]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::APPLIED_BIOMANCY };
