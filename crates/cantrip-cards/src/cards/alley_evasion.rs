use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one —" (CR 700.2): each mode has its own target (CR 700.2c), a creature you control in both modes.
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets::<1, 2>, "Target creature you control gets +1/+2 until end of turn.").targets(&[targets::CREATURE_YOU_CONTROL]),
    mode(effects::return_first_target_to_hand, "Return target creature you control to its owner's hand.").targets(&[targets::CREATURE_YOU_CONTROL]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ALLEY_EVASION };
